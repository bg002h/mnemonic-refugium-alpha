# Fold J3 spec: review r3 fold (Opus, high)

Input: `design/agent-reports/fold-j3-spec-r3.md` (r3: 0C/4I/6M/1N, head
`a4e34c5e`). Branch `spec/fold-j3`, base of this fold `bed7aff6`.

**SHAs.** (a) SPEC + TRACE + WORDING_REVIEW `e89f88a9`; (b) FOLLOWUPS
`b909d668`; (c) this report (the commit that adds it).

**Outcome.** 4 Importants applied with the reviewer's fix text (I-1,
I-2, I-3, I-4). N-1 applied (one line, checked against BIP-85's text).
M-1 to M-6, I-4's wording note and the design concerns deferred to
FOLLOWUPS `mr-fold-j3-spec-r3-deferred-minors` (`deferred-minor`, owning
phase the J3 plan). **1 STOP**: J3-OPEN-R3 Q1 (the older-epoch line
after an AT43 line of a compromised shape), marked
`<!-- J3-OPEN-R3: Q1 -->` in §5f *Paths*, options in §5f's new paragraph (L24072)
"J3-OPEN-R3 questions", FOLLOWUPS `mr-fold-j3-r3-open-questions`
(`open`). No J1/J2 text, J3-OPEN, J3-OPEN-R1 ruling or closed r1/r2
Important is changed.

## Per finding

Line numbers are at `e89f88a9`.

| id | applied / STOP | where (after the fold) | note |
|---|---|---|---|
| I-1 | applied | SPEC §5f *The chain*, warning L23007-23018; Build impact (2) L10192-10193; TRACE new row `fj3_retired_hot_warning` (after `fj3_at48_r_empty`) | the reviewer's text verbatim, plus "no line when the positional card has no hot seat" (beyond-literal 1) |
| I-2 | applied | SPEC `--held` bullet L22954-22964; Build impact (3) L10196-10197; TRACE new row `fj3_held_binds_by_seed` (after `fj3_compute_same_seed_across_cards`) | the reviewer's text, two edits (beyond-literal 2, 3) |
| I-3 | applied | SPEC heir page L23852-23862; Build impact (6) L10218-10219; TRACE `fj3_proc_page_heir_chain` extended | the reviewer's command, plus a KIT_PLATES gloss (beyond-literal 4); row pins measured (beyond-literal 5) |
| I-4 (a) | applied | SPEC AT48 L23602-23606 and L23609-23612; older-epoch line L23187-23191; Build impact (5) L10211-10213; TRACE `fj3_at48_text`, `fj3_at48_member_runs`, `fj3_at48_member_no_plates`, `fj3_od_at48_reads_e_s`, `fj3_od_at43_reads_e_s` | AT48 line only, as the fix says; the AT43 case is Q1 |
| I-4 (b) | applied | SPEC "E and S" line L23633-23647 | the reviewer's clause verbatim |
| N-1 | applied | SPEC L22850-22851 | adds "; a BIP-39 child at `m/83696968'/39'/{language}'/{words}'/{index}'`"; BIP-85 (bitcoin/bips `bip-0085.mediawiki`) states both "m/83696968'/{app_no}'/{index}'" and "m/83696968'/39'/{language}'/{words}'/{index}'"; no TRACE row quotes the line |
| M-1 … M-6 | deferred | FOLLOWUPS `mr-fold-j3-spec-r3-deferred-minors` | owning phase the J3 plan |

WORDING_REVIEW J3-W120 to J3-W125 (auto-approved): the `hot` warning
(new), AT48's two forms and the older-epoch line with `--compromised`
(changed J3-W95, J3-W53, J3-W117), the "E and S" clause (changed
J3-W97), the heir page sentence (changed J3-W80). The section header
range now reads J3-W1 to J3-W125.

## I-1: what binds through the positional card (checked)

| input | binds how | result |
|---|---|---|
| seat ITEMs `@<i>`, `ms1@<i>`, `signer@<i>`, plain or `--destroyed` | seat number on the positional card | warned since r2 |
| `--held @<i>`, the hot seat `@<h>` included (its letter is its child letter) | seat number on the positional card | warned since r2; with I-2 now read by seed, consistent with the warning |
| `hot`, plain or `--destroyed` | the positional card's hot child | **new line (r3 I-1)** |
| letter ITEMs `@<L>`, `ms1@<L>`, `signer@<L>` | explicit letter; only the positional card's seatless hot parent | another letter is refused (AT86), fail-closed; no line |
| `root`, `--root-letters` | explicit letters, read on every card | no binding; no line |
| `mk1@<i>` (plain or `--destroyed`) | seat number, privacy only | the output names only the seat number (<exposed>, <seats>, AT42 "nothing moves"), the same on both readings; no line |
| `card`, `journal` | no seat | no line |
| outputs keyed to the positional card (AT33's seat list, AT37, AT43's counted-as-gone lines, AT46's destroyed form, AT50) | outputs, not inputs | not the I-1 class; a re-run with the live card as the warnings say reads them on the live card |

## Beyond-literal

None of these gives the user a different verdict, refusal or exit code
from the fix text's evident meaning:

1. I-1: "(no line when the positional card has no hot seat: step 7
   refuses `hot` there, AT79)". The fix's line cannot be filled without
   the positional card's hot entry; AT79 already refuses, fail-closed
   (the M-4 class, filed with it).
2. I-2: "holds nothing on `c`" became "does not hold that seat of `c`".
   The fix's own rule (the seats of `c` a held seat's seed fills) holds
   a different seat number on `c` when the seed fills one there; "holds
   nothing" would contradict it in that case.
3. I-2: the "read `--held` this way" list also names *Carriers*' hot
   clause ("`@<h>` is not in `--held`", read on `c` as "`c`'s hot seat
   is not among the runner's seats on `c`") and AT50's "a seat it fills,
   other than the hot seat, in `--held`". Both are uses of `--held` on a
   card; the fix's first sentence ("On each card given, a `--held` seat
   stands for its seed") already governs them, and its definition of the
   runner's seats includes `c`'s hot seat. On the positional card both
   read as before.
4. I-3: "KIT_PLATES here the mk1 plates your kit holds for that card
   (`member` refuses a plate of another card)". The page's step 1
   defines KIT_PLATES as every kit plate; given to `member` on one
   card, a plate of another card is refused (measured below, exit 1),
   so the fix's command filled by the page's definition fails as
   printed in the reviewer's own scenario (Bob's kit after S holds S's
   H-plate). The reviewer's row fills it with N's B- and F-plates only;
   the gloss says that. (`export`'s "spend line of" command, which binds
   exactly that card's plates, is an alternative wording; not taken,
   since the reviewer's row decides the form.)
5. I-3's row: the reviewer pinned K = 0 with "your seeds sign it";
   measured, Bob's seed C gives 1 of 2 signatures on shape 0's 2 of {B,
   C, F}. The row pins K = 1 for "your seeds sign it" and K = 0 with its
   measured line, and the another-card refusal.
6. I-4: the older-epoch line after an AT43 line keeps `--for-spend`
   (the literal fix); `fj3_od_at43_reads_e_s` pins that and the
   "migrate on spend" line its run prints (shape 0 there is not
   compromised, so Q1's options agree on that row).
7. I-4 (b): the clause prints on every "E and S" line, as the fix
   places it, also on a `--destroyed`-only run with no sweep order
   (where it is vacuous). Not conditioned: the fix text decides it.
8. I-4 (a): the heir page (I-3) keeps plain `--for-spend`: the
   reviewer's I-3 text decides it, the page names its own destination
   and disclaims "migrate on spend", and the card it sweeps is not known
   to be compromised. §7a needs no change: it copies no AT48 command,
   and its label already says "pass `--compromised` to every `mr
   member`". Procedure 2 step 2's "`mr member … --for-spend`" is
   descriptive (M-6, deferred); measured, `--compromised` keeps the
   "key @1 alone spends now" warning, so the sentence stays true.
9. Build impact (2), (3), (5), (6) and FOLLOWUPS `mr-fold-j3-build`'s
   matching lines name what r3 changes (factual syncs, as r2's fold did).

## STOPs

- **J3-OPEN-R3 Q1**, the older-epoch line's `--compromised` when the
  line it follows is an AT43 line of a compromised shape. AT43 prints
  before AT48 and judges every shape with a gone seat, compromised or
  not, so on a run with a plain and a `--destroyed` item the older-epoch
  line can follow an AT43 line of a shape in the sweep order; without
  `--compromised` its command prints "migrate on spend" (the I-4
  failure), while the new "E and S" clause forbids that destination.
  Options: **A** (written): only after an AT48 line, as r3's fix says;
  **B**: whenever the shape of the line it follows is compromised (in
  the sweep order); **C**: B, plus a non-compromised shape on a card of
  the sweep order. **Recommended: B** (the same failure; a shape with no
  `T_c` seat is safe to migrate within, so C adds nothing). A row for B
  needs a new fixture; the paragraph sketches one
  (`wsh(or_d(multi(2,@0,@1),and_v(v:pkh(@2),after(999000))))`,
  `delta-blocks 52560`, `ms1@0 --destroyed ms1@1 --destroyed signer@1
  --held @2`), not run.

## Commands run

Binary `target/debug/mr`, `mr 0.1.0-dev (a4e34c5e)` (code unchanged
since: `bed7aff6` adds only the r3 report); `mk 0.13.0`. Seeds and
records from `mr-check-scratch/fx/N.sh`; fixtures built in the
scratchpad. Tip `--height 1000000 --time 1900000000`.

- **N** (`create --shapes N.shapes --network testnet … --seat-map B,C,F
  --hot-cold-seed`): exit 0, the string `N_CARD` gives; Bob's plates for
  seats @0 (3 strings) and @2 (2 strings) from its "kit mk1 plate for
  seat @0"/"@2" `mk encode` lines, exit 0.
- **OD** (TRACE's command): exit 0, string
  `mr1q2qyyter2scsqzyh40veqyppqqxpxpgnxjakqq08evqhsjxce4v2m2ysrxu46sepra64mgty`,
  "slot 0: the @1 path opens at height 1,051,560 (≈ 2031-02-02)"; its
  kit plate for seat @0, exit 0.
- **I-3, the heir page's command** (`mr member <N> --network testnet
  --shape K --epoch 0 --slot 0 --for-spend --seeds "<seed C>" --keys
  "<B-plate>" "<F-plate>" --height 1000000 --time 1900000000`, flags in
  the page's order): K = 1: exit 0, "path @1: your seeds sign it; opens
  328 days after each UTXO confirms"; K = 0: exit 0, "path 2 of @0, @1,
  @2: your seeds give 1 of the 2 signatures it needs; the rest: @0 or
  @2; open now"; K = 1 with a third plate of another card (seat D's key,
  stub 1160cd94, minted with `mk encode`; S's H-plate is not built
  here): exit 1, "mr: the mk1 plates are not bound to this card: its (0,
  0) stub is 9229657a or 3b7d256c; plate 3 carries 1160cd94 …". N is
  epoch-less: no "migrate on spend" line; stderr's step (3) says
  "DESTINATION is an address of a wallet of your own, never this card's"
  at K = 1.
- **`export` on N** (Bob's kit): exit 0; it lists "member (0, 0) [card
  dfff4792] … shape 0" and "… shape 1" and prints a "spend line of
  [card dfff4792, shape K …]" `mr member` command per shape, so E, S and
  K are readable from it.
- **I-4, AT48's command on OD** (`mr member <OD> --network testnet
  --epoch E --slot 0 --for-spend --compromised --height 1000000 --time
  1900000000 --seeds "<seed C>" --keys "<OD plate @0>"`): E = 0: exit 0,
  "path @1: your seeds sign it; open now", stderr "destination (§7a):
  never a member of a compromised card; …" with (a) to (c), 0 lines
  starting "migrate on spend", "warning: key @1 alone spends now"; E =
  1: exit 0, "path @1: your seeds sign it; opens 2031-02-02 (322 days)",
  the destination line, no migrate line. Without `--compromised`, E = 0:
  exit 0, a line starting "migrate on spend: when you spend from an
  older epoch anyway …" (pinned in `fj3_od_at43_reads_e_s`).
- **I-4, `fj3_at48_member_no_plates` with `--compromised`** (N, shape
  1): seeds B, C, F, no `--keys`: exit 0, "path @0: your seeds sign it;
  open now", the destination line; seeds C, F and the B-plate: exit 0,
  "path @1: your seeds sign it; opens 328 days after each UTXO
  confirms"; seeds C, F, no `--keys`: exit 1, "mr: seat @0, letter B: no
  seed and no plate given …". Every pin holds.
- Not run: `mr lost-or-stolen` (not built at this head; the I-1 and I-2
  pins and the I-4 "E and S" clause run in the J3 build), and HN's
  `fj3_at48_member_runs` (HN not rebuilt here; the same `member
  --for-spend --compromised` flags run on HN in `fj3_destination_rule_lines`).
- Printed commands checked against clap and step order: the new
  commands contain no "…"; `--compromised` is a bare flag (`member
  --help`: "refuses unless --for-spend, which prints the destination
  rule"), so `--for-spend --compromised` passes clap and the
  `--for-spend` precondition; the I-1 warning's re-run swaps the cards
  only (no flag change; card strings before `--held`).

## Gate (commit (a), captured once)

```
4040 rows with a Quote column: 3419 quote spec text, 621 cite none; 197 rows with a quote the spec does not hold (199 pieces: 0 new, 199 allowlisted); 0 stale allowlist entries; 0 unparsed
trace-quote-check exit=0
Ran 22 tests in 0.008s
OK
test_trace_quote_check exit=0
fj3 duplicate names: 0
fj3 rows: 108
J3-OPEN-R3 markers: SPEC 1 spot (+1 in the questions paragraph's text), TRACE 0
```

No allowlist entry was added; no quote was stranded. After commit (b)
the check reads the same.

## Fold accounting

Author of this fold: Opus, high. A re-review should read first: the I-2
sentence's two beyond-literal edits (2, 3), the heir page's KIT_PLATES
gloss and its row (4, 5), and Q1.

author: Opus, high
