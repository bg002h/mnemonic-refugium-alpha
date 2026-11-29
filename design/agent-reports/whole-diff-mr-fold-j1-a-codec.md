r1 a-codec: 0C/2I/3M/2N

# Whole-diff review, fold J1 build, slice a-codec (r1)

Reviewer: Opus, high. Head 69082217, base 29d99ab8. Slice: mr-codec
chain.rs, chain_text.rs, header.rs, history.rs, hot.rs, identity.rs,
card.rs, chunked.rs, error.rs, guard.rs, network.rs, eval.rs, lib.rs,
fold_j_pages.in, corpus_m4/5/6/10a.rs; tests fj1_wire.rs, fj1_chain.rs,
fj1_codec/, vectors/fold_j1_identity.json. This is r1, so no finding
comes from an earlier round's fix commit.

## Method (measured)

- I exported the head with `git archive 69082217` to
  /scratch/code/shibboleth/review-a-codec-69082217 (off /tmp, own target).
  Baseline `cargo nextest run --locked -p mr-codec -p mr-cli`: 3931/3931
  passed, 34 skipped.
- `python3 scripts/fold-j1-identity.py --check`: "matches (6 cards)".
- I ran 15 one-line mutants, each over the full suite (logs in `mut/` of that
  directory). Killed: m1 Kind `>`→`>=` (3 fails); m2 room ignores addenda
  (8); m3 AT74 <d'> always the base card (3); m5 an addendum linked through a
  successor not retired (1); m6 no set peers (2); m9 next seat min (14); m13
  history hot-seat test on shape 0 (5 fj1_hot rows); m14 set-wide e_hi min
  (2); m15 room of a retired positional card (1); m17 report without the
  predecessor's addenda (1). **Survived: m4, m16 (the two Importants below),
  m10 (Minor M1).**
- Spec text checked against `design/SPEC_refugium_mr1.md` §3 *Shapes* (the
  grammar, decode texts, canonical rules 1/2/4/5/9, Identity) and §5d.

## Important

### I-1 [build] The carried test's round leg cannot fail: no row reports a privacy replacement's shape

- Code: `crates/mr-codec/src/chain.rs:596-605`. A shape is "changed" when a
  seat it uses differs in letter **or round** between the holder card and
  the successor. The code is right today.
- Mutant m4 replaces `|| round(&cards[c], i) != round(s, i)` with
  `|| false`. All 3931 tests pass.
- Failure the suite would let through: take a privacy replacement (`--replace
  @2 --word1 @2=F1`, the same letter at round 1; `fj1_succ.rs::privacy_args`).
  Under m4, N's shape 0 (which uses @2) would be reported "carried over,
  same addresses as card <dN>" (AT8). `export` would then print "carried
  shape: … the same addresses, scanned on both cards", and step 3 of the
  order of a successor says "Carried shapes are not swept". The addresses
  are new (new round, new path), so the holder is told not to sweep a shape
  whose addresses moved. That is a wrong report.
- Why no test catches it: rows `fj1_decode_report_carried_and_swept` and
  `fj1_succ_report_at8_at9` (TRACE L6245, L6341) use only S (a seed
  replacement, where the letter changes). `fj1_succ_at77_privacy_replacement`
  checks AT77 only.
- Fix: extend `fj1_succ_at77_privacy_replacement`, or add a leg to
  `fj1_succ_report_at8_at9` and its TRACE cell:
  - "SP (`privacy_args`): stdout holds `at9(0, <idSP0>, 0, <dN>)` and
    `at8(1, <idSP1>, <dN>)`, and no `at8(0, …)`";
  - "`mr decode SP --network testnet --card N` prints the same two lines".

### I-2 [build] The no-path-convention leg of *Which kind a reader sees* cannot fail

- Code: `crates/mr-codec/src/chain.rs:546`, `!pred.header.path_convention ||
  …` (spec §5d: "read a successor as a **room successor** when its
  predecessor … has no path convention, or when every card seat …").
- Mutant m16 replaces it with `false || …`. All 3931 tests pass.
- Failure the suite would let through: take the room successor of an
  `upgrade` card at explicit paths (row `fj1_succ_no_path_convention_then_runs`;
  the successor's seats are at round 0 there, the row asserts it, and the
  predecessor has no rounds field). The round test alone then gives
  carry-over, because 0 > 0 is false. The successor's shape at slot 0 would
  be reported "carried over, same addresses as card <dU>" (AT8), and `export`
  would print a "carried shape" line. Every address moved: explicit paths
  became convention paths. That is the same wrong-report class as I-1.
- Why no test catches it: `fj1_decode_kind_from_rounds` (TRACE L6247) quotes
  this clause but drives only convention predecessors (R4, SC, SC2), and
  `fj1_succ_no_path_convention_then_runs` asserts no report line.
- Fix: in `fj1_succ_no_path_convention_then_runs`, assert that `ok.stdout`
  holds "shape 0 (id <idOK0>): new on this card" (or AT9 if the display ids
  match) and "shape 0 (id <idU0>) of card <dU>: dropped by this card: sweep
  its funds into a shape of this card", and holds no "carried over". Then
  add `mr decode OK --card U` with the same lines. Add the leg to TRACE row
  L6247's cell.

## Case tables (rules this slice implements)

**Decode texts, refusal order** (header.rs:1225-1360; spec L11066-11079,
"when the later of its two flags is read"):

| input | refused at | text / outcome |
|---|---|---|
| successor + addendum | bit 2 | "the successor and addendum flags are both set" |
| addendum, no shape table | bit 3 | "an addendum card without the shape table" |
| addendum + bundle | bit 4 (before bit 5) | "an addendum card with a bundle list" |
| successor or addendum, no convention | bit 5 (before rule 2's shape-table text) | "a successor/an addendum card without the path convention" |
| σ_base = 0 | when σ_base is read, before n_new | "σ_base is 0 on an addendum card" |
| S_total < σ_base+ΣS_k | after every S_k | "S_total is t, below the addendum's slots x … y" (no K=1 clause) |
| n_new > m | when m is read (written map), else card.rs:1546 | "an addendum card adds n seats but has m" |
| unused parent seat below m − n_new | — | decodes (rule 5 covers only the new seats) |
| m ≠ top+1 (written) | card.rs:1550 | "card seat @m−1 is used by no shape" |
| successor flag alone, card ends | — | HeaderTruncated (no longer a reserved flag) |

The link is written and read straight after the horizon field
(header.rs:756-774, 1269-1290). Both forms (card and set id) keep it, so
the link fields are in B. The identity script matches the bits.

**Links, live and retired** (chain.rs:221-365; spec L20996-21024):

| cards given | link | live base / retired |
|---|---|---|
| A, N | A→N (set id) | N live, A live addendum |
| A, SA | A→SA (pred_set_id) | SA live, A retired |
| N, S | S→N (digest) | S live, N retired |
| A, N, A | copy unlinked | read once (R6) |
| two groups | — | singleton first, else first outside the positional card's group |
| S1, S2 of N | — | AT7, each a live base |

**Room signal and next slot** (chain.rs:463-481, 812-852): the room comes
from the last live addendum in σ order (S_total − σ_base − ΣS_k), or the
base's own room, or an addendum's own room when it is read alone. A retired
positional card takes its first live base's room. σ_base is ΣS_k over the
base and its addenda given. The next seat is the maximum m.

**Report kind** (chain.rs:545-551): Room when the predecessor has no
convention, or when every common seat's round rose. Otherwise carry-over:
slot match, AT8 only when no seat letter or round changed, else AT9; the
slot's chain card not given gives "its chain card was not given". On a room
successor, a display-id match gives AT9, else "new on this card". An
unmatched chain shape is "dropped".

## Create-input table (printed commands in chain_text.rs)

Every flag the texts print exists in clap at 69082217:

- `mr address`/`member`: `--network --shape --epoch --slot --index --seeds
  --keys --seat-check --kits-updated --height --time --card --for-spend --as`.
- `mr verify`: `--card --network --seeds --keys --seat-check --digest`.
- `mr create`: `--supersedes --addendum-to --card --no-other-addenda --room
  --shapes --replace --keys --word1 --hot-child --first-hot-child
  --hot-record --hot-key --hot-parent-passphrase --hot-parent-fp
  --retire-child --compromised --sibling --horizon`.
- `mk encode`: `--xpub --origin-fingerprint --privacy-preserving
  --origin-path --policy-id-stub`.

Each command shape ran, unchanged, in my baseline suite run:

- AT4: `fj1_add_at4_runs`, `fj1_add_at4_chunked_card_runs`.
- AT5: `fj1_add_at5_runs`, `_hot_shape_runs`.
- Chain-key `mk encode`: `new_kit_plates`.
- `no_path_convention`, `carry_over_flag`, `NO_REPLACE`: `fj1_succ_*_then_runs`.
- AT84: `fj1_hot_at84_then_each_remedy`.
- The kept-hot-child warning's `--retire-child`/`--compromised`:
  `fj1_hot_room_keeps_child_warning`.
- `kept_child_(record_)unconfirmed`: `fj1_hot_room_keeps_unconfirmed_child_then_runs`.
- AT80/81/83 hot flags: `fj1_hot_at80_flags_run` et al.
- AT10: `fj1_stub_at10_then_runs`.
- AT53 and the addendum check line: fj1_kits.

**Advice lens.** `TakenBy::Card` ("card <d>'s") reaches only the child
search (`chainrun.rs:1092`, NewChild). So `HotOnLetterNotFree`'s "drop
`--hot-on`" never reaches a run with no `--hot-on` typed. AT6's `create`
remedy, followed literally, can next meet step 4's usage text, which names
its own remedy. None of these gives a wrong card, a wrong seat or an
unrunnable command.

## Special attention

- `HistoryCard::from_card` (history.rs:328-352). The hot-seat test now runs
  on the shape that holds the seat, at its local `@j`. This is
  `unit_walk(descriptor)`, equal to the evaluator's walk (eval.rs:534). The
  single-shape and shape-0 cases are unchanged, because j = s there. The
  change is correct by §3 ("the hot seat is in exactly one shape") and is
  pinned by mutant m13 (5 fj1_hot rows fail). It also fixes a fail-closed
  master defect: `--hot-on` naming a K≥2 card whose hot seat sits in shape
  k≥1 was refused as failing the hot-seat test.
- Wire and header against the spec: grammar order, widths (64/64,
  64/8/5), and fields (j)/(k) on shape 0 of an addendum all match. Rule 4
  and rule 9 apply to shape 0 of an addendum (card.rs:1403). B_k uses the
  written mapping (identity.rs:291). The writer refuses an addendum through
  the one-shape path (card.rs:2081), and `chunked` routes it to the shapes
  path.

## Minor

- M1 [build] `chain::at10_applies` (chain.rs:647) is dead: mutant m10
  (always false) passes. AT10 is decided in seating.rs:2549. Fix: delete it,
  or route seating through it.
- M2 [build] No fixture puts a link field after a horizon field (all six
  identity cards have horizon None). The reader and writer agree by reading,
  but a symmetric reorder would pass. Fix: give SA (or a seventh card) a
  horizon in `scripts/fold-j1-identity.py`.
- M3 [build] On an addendum, `Header::room` holds S_total − Σ S_k, not the
  addendum's room. The doc at header.rs:444 is misleading. The chain code
  computes the room correctly; the risk is latent misuse. Fix: correct the
  doc, or add an `own_room()` accessor.

## Nit

- N1 [build] AT74's overlap text names the base card as <d'> ("two addenda
  were each made without the other") when the first addendum's σ_base is
  below the base's Σ S_k. Only a crafted card reaches this (chain.rs:792).
- N2 [build] fold_j_pages.in's co-signer page keeps the spec's ragged line
  breaks ("…seat (one quoted value each),\nleaving `--keys` out…") instead of
  the §5c wrap.

Design line (ungraded): AT8 says "same addresses" without comparing the
shape's display id. That is safe for cards `create` makes; a crafted
successor could be reported as carried.

0 / 2 / 3 / 2
