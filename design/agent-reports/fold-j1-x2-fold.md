fold: 9abdc8e8 gate pass

# Fold J1: the X-2 (c) text set and the ratify's I-1/I-2 (O-3, O-4)

Branch `spec/fold-j1`, base `14b9f279`, fold commit `9abdc8e8` (not pushed). Owner approval
(Brian, 2026-10-13, typed): the final text set, all of it, and wordings 1-4 of
`fold-j1-x2-consensus-ratify.md` "Wordings for owner approval (final)". Ruling (c) is
decided. Every text below is transcribed by replaying the gated scripts. None is
re-decided. Stops: 0.

## Applied (in order)

1. **r4 I-1 consensus, as written.** `patch` of
   `/scratch/code/shibboleth/scratch-r4i1-consensus/{SPEC_refugium_mr1,FOLLOWUPS,TRACE_mr_v0_1}.md.diff`
   on head. It adds Build impact (33), AT12's replaced lines (one per retired card that
   uses the seat), the *Seating in a chain run* sentence, the FOLLOWUPS (33) line and the
   three `fj1_at12_replaced_*` rows.
2. **X-2 consensus "Final text set", items 2a-2j.** Script:
   `python3 -I /scratch/code/shibboleth/scratch-x2-ratify/gate/apply_x2_consensus.py design`.
   It is byte-identical to the writer's copy in `scratch-x2-consensus/gate/`, and so is
   `at11_bullet.txt`.
   - 2a: §5d, the bullets *Its unused parent seats* and *Its unused parent seats need no
     key*;
   - 2b: the AT11 pointer;
   - 2c: the AT12 fill clause;
   - 2d: §7 `--seat-check` (E-2);
   - 2e: the addendum check line (E-3 as amended);
   - 2f: four pointers;
   - 2g: Build impact (34), (35) and (36);
   - 2h: FOLLOWUPS: the surfaced line, (34) to (36), and O-2;
   - 2i: TRACE fixture F′ and three parentheticals;
   - 2j: TRACE rows `fj1_at11_unused_parent_seat_seed`,
     `fj1_x2_unused_parent_seats_need_no_key` and
     `fj1_kit_addendum_check_line_names_parent`.

   The script's output: "row lines 20022 20049 21245 / applied: SPEC 2 bullets, AT11
   pointer, AT12 clause, E-2, E-3, 4 pointers, (34)-(36); FOLLOWUPS surfaced, (34)-(36),
   O-2; TRACE F′, 3 parentheticals, 3 rows".
3. **Ratify I-1 (O-3) and I-2 (O-4).**
   `python3 -I /scratch/code/shibboleth/scratch-x2-ratify/gate/apply_x2_ratify.py design`
   printed "applied: SPEC AT53 gloss (O-4), AT53 print rule (O-3)".
4. **FOLLOWUPS from the brief**, on top of the chain. This is additions only: 0 lines
   removed and 42 lines added against the step-3 file (see "FOLLOWUPS added").

**Notes for the fold report only** (the consensus "Revised fold order" step 3; none of them
changes a file):
- **The AT11 §3 erratum.** In `fold-j1-r4-i1-consensus-text.md` §3, and in the ratify's
  §5(c) that repeats it, "their exit 0 holds under every option, because F fills N's @2"
  is wrong. F filling N's @2 only spares the seed from refusal. Rows
  `fj1_add_order_commands_run` and `fj1_kit_at53_runs` hold exit 0 only under the AT11
  rule (*Its unused parent seats*), and now also under (c).
- **The r4 I-1 ratify's M-1 erratum.** Option B's description omitted the §5c refusal and
  its context-dependence cost. It changes no file, and the decision supersedes §3's
  options.
- **X-1 is moot.** The E-3 record clause that it fixed ("and also where any of the
  holder's own seats is one no shape of the addendum uses …") is removed by the X-2 set.
- **The owner's ruling (c)**, 2026-10-13, reverses review r3 I-2's ruling. On an
  addendum, a parent seat that no shape uses is never required or checked, in any verb.
  The spec records this in the *need no key* bullet's closing parenthetical and in (36).

## Byte-equality check

- Before step 1, head was cmp-equal to `scratch-x2-consensus/gate/design.orig/` (all
  three files).
- After step 1, each file was cmp-equal to `scratch-x2-consensus/gate/design.r4i1/`:
  ```
  step1 SPEC_refugium_mr1 == design.r4i1
  step1 FOLLOWUPS == design.r4i1
  step1 TRACE_mr_v0_1 == design.r4i1
  ```
- After step 2, each file was cmp-equal to `scratch-x2-consensus/gate/design.final/`:
  ```
  step2 SPEC_refugium_mr1 == design.final
  step2 FOLLOWUPS == design.final
  step2 TRACE_mr_v0_1 == design.final
  ```
- After step 3, each file diffed empty against the working tree of
  `/scratch/code/shibboleth/scratch-x2-ratify`, the ratified end state:
  ```
  final SPEC_refugium_mr1: diff empty (byte-equal to scratch-x2-ratify)
  final FOLLOWUPS: diff empty (byte-equal to scratch-x2-ratify)
  final TRACE_mr_v0_1: diff empty (byte-equal to scratch-x2-ratify)
  ```
- The `git status` of `scratch-x2-ratify` shows only `M design/FOLLOWUPS.md`,
  `M design/SPEC_refugium_mr1.md`, `M design/TRACE_mr_v0_1.md` and the untracked `gate/`.
  So no test file was touched, and this fold has none.
- `scratch-x2-ratify` sits at `3d358732`, not `14b9f279`. The commits between them are
  agent reports only, and SPEC, TRACE and FOLLOWUPS have not changed since `9f15e64d`.

The step-4 FOLLOWUPS additions come after this check, by design (the brief's FOLLOWUPS
step).

## FOLLOWUPS added

Before adding, I checked for duplicates: none of the six slugs or labels existed. The
script asserts each anchor matches once.

- **O-2: already present** from step 2 (item 2h). It is in `mr-fold-j1-build` and covers
  `fj1_gate_wrong_value_refused` and `fj1_gate_missing_refused`, with the exact
  replacement runs and both parenthetical replacements. Status `owed-to-build`. Not added
  again.
- **`mr-fold-j1-build`, new lines after O-2**, all `owed-to-build`:
  - **r4 I-2**, **r4 I-3** and **r4 I-4** [row-text]. Each cites
    `fold-j1-spec-r4.md` (`1feb9f1c`) and the report's exact Fix text, and each is
    must-fix in the J1 build's RED commit under the thrash breaker. The strings each fix
    replaces were checked present once in the post-fold TRACE. They survive the fold's
    edits, including the changed parenthetical of `fj1_stub_plate_passes_across_chain`.
    All eight row names they cite resolve once.
  - **X2R O-4.** This one is beyond the brief's list (see "Points for the controller",
    item 2). It covers AT53's THEIR_KIT_SEAT_CHECKS taking the new card's kit-sheet
    values, and AT53 printing in every kit (O-3). It says the fold adds no numbered Build
    impact item for this, and that the toolkit manual changes in lockstep. It names the
    missing RED row: the ratify's AXP case.
- **New entry `mr-fold-j1-spec-r4-deferred-minors`** (`deferred-minor`). It lists:
  - r4 M-1 to M-10 and N-1;
  - X2C (the consensus text) M-1, M-2, M-3 and N-1;
  - X2R (the ratify) M-1 to M-5 and N-1, noting that X2R M-1 to M-3 and N-1 are X2C's
    items.

  Each item is listed by id and report.
- **New entry `mr-fold-j1-addendum-hot-parent-seat`** (`open`, owning phase: the J1 build
  before its RED commit, tier `v0.1-blocker`). It is the must-decide on two questions:
  - can an addendum's parent HOT seat, found only through the bundle entry (§5c), be an
    unused parent seat?
  - if so, does AT4's `"HOT_RECORD"` clause print?

  No fixture has an addendum of a card with a hot seat. The build stops and asks; it does
  not choose.

## Gate output

```
$ python3 -I scripts/trace-quote-check.py
3862 rows with a Quote column: 3241 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ git diff --quiet -- scripts/trace-quote-allowlist.txt
allowlist unchanged (exit 0)
$ grep -c J1-OPEN design/SPEC_refugium_mr1.md design/TRACE_mr_v0_1.md    # as 339760f4's message measured it
design/TRACE_mr_v0_1.md:0
design/SPEC_refugium_mr1.md:0
$ python3 -I scripts/test_trace_quote_check.py
Ran 22 tests in 0.008s
OK
$ cargo build --locked                                                   # target/ in the worktree on /scratch, not /tmp
   Compiling mr-cli v0.1.0-dev (/scratch/code/shibboleth/mr-fold-j1/crates/mr-cli)
    Finished `dev` profile [optimized + debuginfo] target(s) in 2.18s
exit 0
$ git diff --numstat HEAD~1
48	1	design/FOLLOWUPS.md
219	21	design/SPEC_refugium_mr1.md
12	4	design/TRACE_mr_v0_1.md
```

The brief named `339760f4` (the AT10 fold) by the commit of its report, `9f15e64d`, whose
message holds no measurement. The measurement is in the message of `339760f4`.

## Flag table

The commands were parsed mechanically from the fold's added SPEC and TRACE lines: every
backticked `mr <verb> …`, with wrapped lines joined. That gives 17 `verify`, 5 `address`
and 2 `member`. Each was checked against
`cargo run -q --locked -p mr-cli -- <verb> --help` at head.

| verb | flag | uses | in `--help` at head | note |
|---|---|---|---|---|
| verify | `--network` | 16 | yes | |
| verify | `--seeds` | 13 | yes | |
| verify | `--keys` | 14 | yes | |
| verify | `--seat-check` | (in THEIR_KIT_SEAT_CHECKS and row values) | yes | form `[SET_ID:]@I=sc:HEX` |
| verify | `--card` | 16 | **no** | J1-new, Build impact (4) |
| address | `--network` `--shape` `--epoch` `--slot` `--index` `--seeds` `--keys` `--height` `--time` | 4 each | yes | the required `--epoch --slot --index --height --time` are all present |
| address | `--seat-check` | (in `<her values>`) | yes | |
| address | `--card` | 4 | **no** | J1-new |
| address | `--kits-updated` | 4 | **no** | J1-new |
| member | `--network` `--epoch` `--slot` `--for-spend` `--keys` | 1 | yes | `--height`/`--time` come from "+ tip" (`root_fixtures::tip_args`); the second use is "`mr member` in place of `mr address`, `--index 0` left out" |
| member | `--card` | 1 | **no** | J1-new |
| prose only | `--accept-unconfirmed-seeds` | 1 | yes (address, member) | |
| prose only | `--addendum-to` | 1 | no (`create`) | J1-new |

Unknown flags: 0. Every flag missing at head is a J1 flag that the spec defines and the
build adds.

## Derivation table

"once" means the apply script asserts the match count is exactly 1. "cmp" means the
step's result is byte-equal to the writer's or ratifier's gated end state.

| item | source report, section | gate check |
|---|---|---|
| 1 r4 I-1 (SPEC AT12 replaced lines, sentence, (33); FOLLOWUPS (33); three TRACE rows) | `fold-j1-r4-i1-consensus-text.md` (diffs in `scratch-r4i1-consensus/`) | patch clean; cmp to `design.r4i1`; quote check 0 new |
| 2a bullet *Its unused parent seats* | `fold-j1-x2-consensus-text.md` 2a (AT11 §1a + E-1, amended) | once; row quote at L20022; quote check |
| 2a bullet *… need no key* | consensus 2a (D1-D6, D12) | once; row quote at L20049; quote check |
| 2b AT11 pointer | consensus 2b (AT11 §1b) | once |
| 2c AT12 fill clause | consensus 2c (AT11 §1c) | once |
| 2d §7 `--seat-check` | consensus 2d (E-2) | once |
| 2e addendum check line | consensus 2e (E-3 as amended, D11) | once; row quote at L21245; flag table |
| 2f four pointers | consensus 2f (D8) | once; quote check 0 new / 0 stale |
| 2g (34), (35), (36) | consensus 2g (D10) | once |
| 2h FOLLOWUPS surfaced, (34)-(36), O-2 | consensus 2h | once; cmp to `design.final` |
| 2i F′, three parentheticals | consensus 2i (D7, D9) | once; the script asserts that only the two `fj1_gate_*` rows still cite r3 I-2 |
| 2j three rows | consensus 2j (D13-D16) | quote check (3862 rows, 0 new); flag table |
| 3 O-3 AT53 print rule | `fold-j1-x2-consensus-ratify.md` "O-3" Fix | once; diff-empty against `scratch-x2-ratify` |
| 3 O-4 AT53 gloss and clause | ratify "O-4" Fix | once; diff-empty against `scratch-x2-ratify` |
| 4 FOLLOWUPS r4 I-2, I-3, I-4 | `fold-j1-spec-r4.md` § I-2, I-3, I-4 | anchors once; fix strings present once in TRACE; row names resolve |
| 4 FOLLOWUPS X2R O-4 | ratify "O-4" (Build impact sentence) | anchor once |
| 4 deferred-minors entry | r4 § Minor and § Nit; consensus § Residual M/N; ratify § Deferred minors | anchor once; ids transcribed |
| 4 hot-parent-seat must-decide | ratify, "Ungraded design line" | anchor once |
| all | — | `cargo build --locked` ok; `test_trace_quote_check.py` 22 OK; J1-OPEN 0; allowlist unchanged |

## Not covered

- **Addendum commands are not run.** These are the rows' and texts' commands on A, AP, AX
  and AXP, and every `--card` or `--kits-updated` use. Addenda are unbuilt at head:
  there is no `create --addendum-to`, and `verify`, `address` and `member` lack `--card`.
  The J1 build's RED step runs them. The flag table covers only flag names and required
  inputs, not semantics.
- **The quote check** shows that each quote is present. It does not show that a pin
  follows from the text, and it does not check the L-columns.
- **Walk tables** (consensus and ratify) are derived, not executed.
- **The r4 I-2 to I-4 fixes** are not applied to TRACE (thrash breaker). Only their anchor
  strings were checked.
- **The toolkit manual's `mr` chapter** is not touched. Its lockstep is the build's job
  for every new printed line, AT53's included.
- **Prose consistency** beyond the four pointers is not checked (X2C M-2, deferred).

## Points for the controller (no stop)

1. **A dangling citation in approved text.** The FOLLOWUPS `mr-fold-j1-build` surfaced
   line, from the r4 I-1 diffs (step 1), cites "(33) by the review r4 I-1 fold,
   `design/agent-reports/fold-j1-r4-i1-fold.md`". That file does not exist: r4 I-1 lands
   in this fold, whose report is this file. I transcribed it as approved, because
   byte-equality is required. A one-word fix is to cite `fold-j1-x2-fold.md`. It is a
   Minor and is not filed.
2. **X2R O-4's FOLLOWUPS line goes beyond the brief's list.** The ratify's O-4 says
   "Build impact: add to (13) or a new item … one FOLLOWUPS line `owed-to-build`". The
   gated ratify script applies neither, and choosing "(13) or new" is spec text, which I
   did not decide. AT53's printed text changes, so I added the tracking line under the
   "every build-impact item gets an `owed-to-build` line" rule. Drop it if unwanted. The
   spec still carries no numbered Build impact item for O-3 and O-4.

## Wordings for owner approval

These are every printed wording this fold adds or changes, verbatim from the folded SPEC.

1. **New.** The per-seat line in `verify`, `member` and `export` for an addendum's unused
   parent seat, filled or not:
   > "seat @<i>: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it"

   Where something confirms the seed there, today's forms are kept instead:
   - "seat @<i>: confirmed by the Fingerprints TLV";
   - "seat @<i>: confirmed by seed <n> (record <k> agrees)";
   - "(plate <k> agrees)".
2. **New** warning:
   > "`--seat-check` value <p> names seat @<i>, which no shape of this card uses, so it checks nothing"
3. **Changed.** A seed, plate or record line naming such a seat ("seed <n> → seat @<i>",
   "plate <k> → seat @<i>", "record <k> → seat @<i>") ends with no ", sc:<x>".
4. **Changed** AT53 gloss (O-4):
   > "THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give and those the kit sheet that came with the new card gives, each with its flag"
5. **New** addendum kit check line (E-3, approved in the text set):
   > "your check: `mr verify MR1_CARD --card PARENT_CARD --network <net> --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`"

   Its gloss names PARENT_CARD ("the parent card's strings (one quoted value; a chunked
   card's strings together)") and THEIR_KIT_MK1_PLATES ("this kit's mk1 plates of this
   card and of its parent (one quoted value each)"). ` "THEIR_DEVICE_RECORD"` and its
   gloss print only where today's rule prints them.
6. **Wider reach, wording unchanged.** These existing lines now apply in more cases:
   - AT11's "seat @<i> (letter <L>): sits in no shape of this card" now also covers an
     addendum's parent seat that a seed fills by *Its unused parent seats* (2b).
   - AT12's "seat @<i> (letter <L>): replaced on card <d live>; your seed still spends
     card <d old>'s funds until they are swept: keep it" now prints once per retired card
     whose shapes use the seat, and never for a card whose shapes do not (r4 I-1).
   - AT53 now prints in every kit's notes, with or without the Fingerprints TLV (O-3).
