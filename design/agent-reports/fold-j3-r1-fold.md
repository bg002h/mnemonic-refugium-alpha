# Fold J3 spec: review r1 fold (Opus, high)

Input: `design/agent-reports/fold-j3-spec-r1.md` (r1: 0C/10I/14M/5N, head
`38299285`). Branch `spec/fold-j3`, base of this fold `9579433c`.

**SHAs.** (a) SPEC + TRACE + WORDING_REVIEW `0576add1`; (b) FOLLOWUPS
`1042b75a`; (c) this report (the commit that adds it).

**Outcome.** 10 Importants: 7 applied in full (I-1, I-3, I-6, I-7, I-9,
I-10, and I-4's text), 2 applied with a STOP for one point each (I-2,
I-5), 1 not applied (I-8, STOP). Plus N-1 and N-2. **6 STOPs**
(J3-OPEN-R1 Q1 to Q6), each marked `<!-- J3-OPEN-R1: Qn -->` at its spot
(Q5 in TRACE's Gate cell) and listed with options in SPEC §5f's new
paragraph "J3-OPEN-R1 questions". No consensus decision (Q1 B, Q4 D, Q6
B) is changed by any applied fix.

## Per finding

| id | applied / STOP | where (after the fold) | note |
|---|---|---|---|
| I-1 | applied | SPEC *Carriers* L23115-23117; AT43 L23260-23265; TRACE new row `fj3_carriers_held_hot_seat` | the reviewer's row on HS; the gone hot seat's own line has no row of its own (Q6) |
| I-2 | applied, Q1 STOP for one case | SPEC AT44 L23272-23277; AT42 L23308-23313; TRACE new row `fj3_destroyed_hot_parent_compromised` | the fix leaves plain `hot` with a gone, uncompromised parent undecided (Q1); AT42's new form has no row (Q6) |
| I-3 | applied | SPEC AT43 L23243-23245; AT41 L23296-23300; AT46 L23338-23342; TRACE `fj3_at48_r_empty` extended | FOLLOWUPS `mr-fold-j3-at41-empty-list` resolved |
| I-4 | applied, Q2 STOP on one reading | SPEC *The live chain's seats* L23169-23173; *When no command can be printed* L23524-23529; TRACE `fj3_addendum_needs_base` extended | "its compromised and gone seats are its new seats in `T_c`" reads two ways for gone seats (Q2) |
| I-5 | spec text applied; Q3 and Q4 STOP | SPEC *Paths* L23124-23135; status summary and Build impact (3) | gloss measured false (Q3); fixture OD unrealizable as given and row (i) contradicts AT48's clause (Q4): no fixture or row added |
| I-6 | applied | SPEC first-steps page L23616-23620; counted-as-gone <why> L23254-23258; TRACE new row `fj3_destroyed_root_letters_clause` | consequence: `fj3_destroyed_at43`, `fj3_destroyed_never`, `fj3_at48_not_gone` (runs without `--root-letters`) gain the clause; the re-run has no row (Q6) |
| I-7 | applied | TRACE `fj3_at48_member_runs` | consensus item 9's "New" row verbatim, Gate cleared; run below |
| I-8 | STOP (Q5) | TRACE `fj3_destination_rule_lines` text unchanged, Gate "J3-OPEN-R1 Q5" | HN prints no "kit mk1 plate for seat @1" line |
| I-9 | applied | SPEC *The tip* L22960-22964; TRACE `fj3_flag_tip_line_no_check` | placement: the gloss sits after the tip line's closing quote mark, not inside it, since inside the quoted string it would read as printed text |
| I-10 | applied | TRACE `fj3_kit_at72` | run below |
| N-1 | applied | SPEC §5f lead L22779-22780 | "and its open questions" → "its J3-OPEN questions' rulings included" |
| N-2 | applied | FOLLOWUPS `mr-fold-j3-build` Companion | in commit (b) |
| M-1 … M-14, N-3 … N-5, design concern | deferred | FOLLOWUPS `mr-fold-j3-spec-r1-deferred-minors` | owning phase the J3 plan |

Beyond the fix texts, two factual syncs, no design choice: the status
block's summary and Build impact (3) say where openings are read (they
said "epoch 0" only, false after I-5); FOLLOWUPS `mr-fold-j3-build`
lines (3), (4), (5), (6), (9) and (10) name what r1 changes for the
build. WORDING_REVIEW gains J3-W102 to J3-W110 (auto-approved; J3-W107
is AT46's composed empty-<list> form, checked by its pieces).

## STOP list (J3-OPEN-R1)

**Q1 (I-2): AT42's `hot` line when plain `hot` is given and the hot
parent's seed has no carrier left but is not compromised** (e.g. HN,
`hot --destroyed ms1@0 --destroyed signer@0 --held @1`). The fix decides
"`hot` alone" (same child) and "the run also compromises the parent"
(successor's child); here `@<h>` is in <R> for both reasons and the
parent is not compromised, so neither condition holds and AT42's `hot`
line has no decided ending.
- A (recommended): the successor's-new-hot-child form, as when the parent
  is compromised (the parent cannot re-derive the child).
- B: the same-child form (unrunnable: no carrier of the parent is left).
- C: a third text.

**Q2 (I-4): "its compromised and gone seats are its new seats in
`T_c`"** for an addendum given alone. Read literally, a new seat given
`--destroyed ms1@3 --destroyed signer@3` (gone, not in `T_c`) is not a
gone seat, so AT43's successor line and <R> skip it.
- A (recommended): "its compromised seats are its new seats in `T_c`,
  and its gone seats its new seats that are gone" (the general rule's
  "likewise").
- B: as written.

**Q3 (I-5): the gloss "`mr current --lead 0 --slot s`'s epoch, where a
deposit made now goes"** is false as printed (measured below): `current`
raises `--lead 0` to `--min-lead` (30 days by default) and may give a
later epoch than e_s; with `--min-lead 0` it treats a lock equal to the
tip as still ahead (epoch 0, "lead achieved 0 days"), where e_s may not.
- A (recommended): drop the gloss; e_s's definition stands alone.
- B: "`mr current --lead 0 --min-lead 0 --slot s`'s epoch, but for a lock
  equal to the tip".
- C: keep it as written.

**Q4 (I-5): fixture OD and its two rows.** (1) OD cannot be built as
given: `OH_TEMPLATE` (`crates/mr-cli/tests/root_fixtures/mod.rs:424`) is
`wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))`; at TRACE's tip H =
1,000,000 member (0, 0)'s lock is unreached, and `delta-blocks` only
moves later epochs (NA's note: member (0, 0)'s lock is the template's).
(2) Row (i) pins "With B as well …", but AT48's clause names only seats
"not in <U>, not in `T_c` and not gone", and on `signer@0 --held @1` B is
@0, the thief's seat, so the line the row pins cannot print.
- A (recommended): OD = `mr create --network testnet --shapes OD.shapes
  --seat-map B,C --keys @0=B0r0 @1=C1r0 --role alice=creator:B --role
  bob=heir:C --no-other-cards-on-these-paths` with the tip, `OD.shapes`
  one block `template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(999000))))`,
  `slots none`, `delta-blocks 52560` (member (0, 0)'s lock H − 1000 is
  reached, member (1, 0)'s 1,051,560 is not; e_0 = 1). Row (i), OD
  `signer@0 --held @1`: "you cannot sweep shape 0 now with the seeds you
  hold. Its C path opens to you at height 1,051,560; then sweep it with
  `mr member …`." and no "With" clause. Row (ii), OD `--destroyed ms1@0
  --destroyed signer@0 --held @1`: "shape 0: frozen until height
  1,051,560, then spendable by C (its C path)", then the older-epoch
  line. Measured below on this shape.
- B: as A, but AT48's "With" clause also names a `T_c` seat the runner's
  set still reaches (the reviewer's apparent intent; a design change of
  the clause).
- C: leave OD and its rows to the J3 plan.

**Q5 (I-8): the plate in `fj3_destination_rule_lines`.** HN's `create`
prints `kit mk1 plate for seat @0` and `@2` (both "(kit bob)") and no
`kit mk1 plate for seat @1` line (alice's role lists B and D, bob's D;
seat @1 has only "extra plate for seat @1"). The row's text is
unchanged (it still passes records, which K3c refuses).
- A (recommended): "the plate the `mk encode` command of HN's \"extra
  plate for seat @1\" line prints" (measured below: exit 0, the (b) and
  (c) lines print).
- B: `--seeds "<seed B's words>" "<seed D's words>"` and no `--keys`.

**Q6 (I-1, I-2, I-6): rows for new printed texts and re-runs no fix
gives a row** (run-what-you-print). Drafts:
- (I-1) HS, `--destroyed ms1@E --destroyed signer@E --destroyed hot
  --held none`: exit 0; "seat @2 (hot): counted as gone: its parent E's
  plates and a signer holding it, and the hot device, are destroyed;
  whoever still holds the hot child's own ms1 plate runs this again with
  `--held @2` in place of `--held none`, and the hot seat is not gone";
  its printed re-run is `fj3_carriers_held_hot_seat`'s command.
- (I-2) HN, `hot signer@0 --held @1`: "If you are certain no one has the
  hot device: set up the hot wallet on a new device from the successor's
  new hot child (below), never B's same child".
- (I-6) `fj3_destroyed_root_letters_clause`'s command with
  `--root-letters B,D` added: exit 0; no "counted as gone" line; "no seat
  is left without a plate or signer: every shape spends as before".
- A (recommended): add these cases. B: leave them to the J3 plan.

## Run what you print

Binary `target/debug/mr`, `mr 0.1.0-dev (9579433c)` (`cargo build
--locked -p mr-cli`, target on /scratch: ok). Tip H = 1000000, T =
1900000000. N is the checker's N′ (`mr-check-scratch/fx/N.sh`). HN was
built here with TRACE's HN command (`--seat-map B,D,hot --hot-child B:24
--hot @2 --first-hot-child B --seeds "<B>" --keys @0=B0r0 @1=D1r0 --role
alice=creator:B,D --role bob=heir:D --no-other-cards-on-these-paths`,
shapes `J1_TEMPLATE` and `J4_SHAPE_1`, the device name on stdin): exit
0; "kit bob (heir): … mk1 plates: seats @0, @2"; lines "kit mk1 plate for
seat @0: `mk encode …` (kit bob)" and "kit mk1 plate for seat @2: `mk
encode …` (kit bob)"; no "kit mk1 plate for seat @1" line; "extra plate
for seat @1: `mk encode …`". Plates minted with those `mk encode`
commands (exit 0 each). Words and plates elided.

- **I-7** `fj3_at48_member_runs`: `mr member <HN> --network testnet
  --shape 1 --epoch 0 --slot 0 --for-spend --height 1000000 --time
  1900000000 --seeds "<D>" --keys "<HN @0 kit plate>" "<HN @2 kit
  plate>"`: exit 0; "path @0: nothing you gave signs it: it needs @0;
  open now", "path @1: your seeds sign it; opens 328 days after each UTXO
  confirms", "path @2: nothing you gave signs it: it needs @2; open now".
- **I-10** `fj3_kit_at72` case 3: N's `create` with `--role
  alice=cosigner:B`: exit 1, "mr: no role is the creator: add `--role
  NAME=creator:LETTERS`".
- **I-9** (`lost-or-stolen` unbuilt; the shared formatter): `mr member
  <N> --network testnet --shape 1 --epoch 0 --slot 0 --for-spend
  --height 600000000 --time 1900000000 --seeds "<B>" "<C>" "<F>"`: exit
  0; "tip = 600,000,000, ≈ 2030-03-17; this must be the current tip"
  (`member` writes it on stderr; §5f puts the verb's on stdout,
  unchanged).
- **Q5 option A**: `mr member <HN> --network testnet --epoch 0 --slot 0
  --for-spend --compromised --seeds "<B>" --keys "<HN extra plate for
  seat @1>" --height 1000000 --time 1900000000`: exit 0; "(b) a member of
  the new set, once it is in every kit, where such a path is open" and
  "(c) when neither is ready …" (today's text; J3's build changes it).
- **Q3**: `mr current <N> --network testnet --shape 1 --lead 0 --slot 0
  …`: "warning: --lead 0 is below --min-lead 30: the lead used is 30,
  since `current` never offers a lead below --min-lead (§7)". On the
  probe card below with the tip at 999000 (`--accept-tip`), `--lead 0
  --min-lead 0`: "slot 0: epoch 0", "deadline height 999,000 …; lead
  achieved 0 days".
- **Q4**: probe card `create --shapes` one block
  `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(999000))))`, `slots none`,
  `delta-blocks 52560`, seats B, C (N's records), roles alice creator B,
  bob heir C: exit 0. `member --for-spend --seeds "<B>" "<C>"` at epoch 0:
  "path @1: your seeds sign it; open now"; at epoch 1: "path @1: your
  seeds sign it; opens 2031-02-02 (322 days)". `current --lead 0
  --min-lead 0 --slot 0`: "slot 0: epoch 1".
- Every other changed or new row runs `mr lost-or-stolen`, which this
  tree does not build (consensus check K11): not runnable here.

## Gate (commit (a), captured once)

```
4031 rows with a Quote column: 3410 quote spec text, 621 cite none; 197 rows with a quote the spec does not hold (199 pieces: 0 new, 199 allowlisted); 0 stale allowlist entries; 0 unparsed
trace-quote-check exit=0
Ran 22 tests in 0.008s
OK
test_trace_quote_check exit=0
fj3 rows: 99, duplicate names: 0
```

No allowlist entry added; no row's quote stranded. After commit (b) the
check reads the same.

## Fold accounting

Author of this fold: Opus, high. Of the text it adds, the parts a
re-review should read first are the three new TRACE rows, the three
re-pinned counted-as-gone lines (I-6 consequence), the status block's
two synced phrases, and the J3-OPEN-R1 paragraph.

author: Opus, high
