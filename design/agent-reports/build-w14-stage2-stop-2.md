# W-14 stage 2 build, stop 2: a gift bag label without mk1 plates, TRACE says "no `--keys`", the spec's tail prints one

Implementer: Sonnet 5.5, xhigh (resume 2). Branch `build/w14-stage2`, head at the
stop: GREEN 6 (partial) `8ee5cf65` (RED 6 `275a7d60`, golden 6 `e538cb2c`; steps 1
to 5 closed at GREEN 5 `fed98436`).

## Step and rule

Step 6 (item 3), GREEN 6, row `w14s2_gift_every_seat_recovery_runs`. Plan §11
(L1783): "A measured output differs from TRACE or this plan"; the brief's stop
rule (a plan or spec contradiction: never choose).

## What fails

One row of the step's eight, `w14s2_gift_every_seat_recovery_runs`
(`crates/mr-cli/tests/w14s2_cli.rs`), at one assertion, `lacks(&label, "--keys")`.
Every other assertion of the row passes, and with that single line left out the
row passes whole (every command it runs exits as TRACE says).

TRACE L7740 (Rule cell): "QSGF: dana's bag label begins exactly \"sealed: the mr1
card of set 5842e27a293e9313 (digest 941f11a60e10e61c), for gift recipient dana:
open it only to recover this set's funds;\" and its command reads \"`mr export
MR1_CARD --network regtest --seeds \\\"THEIR_OWN_SEED\\\" THEIR_KIT_SEAT_CHECKS
--height HEIGHT --time TIME`\"; **the label holds no \"--keys\" and no
\"THEIR_KIT_MK1_PLATES\"**." The plan (L1015-L1020) words it as the command:
"`mr export` without `--keys`"; its mutant is "the label keeps `--keys
THEIR_KIT_MK1_PLATES`".

Measured (GREEN 6 code, QSGF = `create --template-preset gift-solo` with Q, K0,
`--seeds A`, `--role alice=creator --role dana=gift:A`,
`--accept-creator-cannot-spend`), the label in full:

    sealed: the mr1 card of set 5842e27a293e9313 (digest 941f11a60e10e61c), for gift
    recipient dana: open it only to recover this set's funds; first check that the
    seal is unbroken, and if it is broken tell the creator; once open, run `mr verify
    MR1_CARD --network regtest --digest 941f11a60e10e61c` first, then `mr export
    MR1_CARD --network regtest --seeds "THEIR_OWN_SEED" THEIR_KIT_SEAT_CHECKS --height
    HEIGHT --time TIME` to find this set's funds, HEIGHT and TIME the chain tip's
    height and time when you run it, THEIR_KIT_SEAT_CHECKS the `--seat-check`
    arguments on the sheet in this bag, each with its flag, as the sheet prints it (a
    seed with a passphrase cannot fill its seats in `export` yet, as `mr` takes no
    passphrase: leave it out of `--seeds`, and drop `--seeds` when every seed you
    hold has one; this bag holds no mk1 plate of seat @0: for each such seat a seed
    with a passphrase fills, give that seat's mk1 plate in `--keys`, the creator's
    extra plate of it if the creator kept one, with the value on its label, or the
    mk1 plate of it in a helper's, a co-signer's or another kit that holds one, with
    that kit's `--seat-check` value for the seat, returned to where you took it
    afterwards; without it `export` cannot find that seat's funds until `mr` takes
    passphrases)

The head, the `mr export` command and its absence of `--keys THEIR_KIT_MK1_PLATES`
are as TRACE and spec §5c *A kit that holds no mk1 plate* (L16665-L16688) say. The
text "`--keys`" in the label is the **passphrase clause's bracketed tail**, spec
§5c *Heir card modes*, sealed bullet (L16398-L16411): "[; this bag holds no mk1
plate of seat @<i>…: for each such seat a seed with a passphrase fills, give that
seat's mk1 plate in `--keys`, …]", "the bracketed tail printed only when some seat
the heir's seeds fill is one the card does not key, naming those seats". Here
dana's seed fills seat @0, which the card does not key (a `create` card carries no
Pubkeys TLV by default, `KitCard` seat `keyed` is false), so the rule prints the
tail. The no-mk1-plate paragraph (L16665-L16688) changes the head and the `mr
export` command and says nothing about the tail.

## Why this is a stop

Spec §5c (the tail rule, L16409-L16411) and TRACE L7740 ("the label holds no
`--keys`") cannot both hold for QSGF's label. Either reading changes holder-visible
text, so the build cannot choose.

## The question

For a bag label (and the open mode's recovery line) of a kit that holds no mk1 plate,
does the bracketed passphrase tail still print when a seat the heir's seeds fill is
one the card does not key?

## Options

- **(A) Print it, as the spec's tail rule reads (what GREEN 6 does).** TRACE's "the
  label holds no `--keys`" is then read as "the label's `mr export` command holds no
  `--keys`" (the plan's own wording, L1018). The row's assertion becomes: the
  `mr export` span has no `--keys`, and the label has no "THEIR_KIT_MK1_PLATES"
  (true). It needs a TRACE Rule-cell correction (one phrase), no spec edit and no
  code change; the row passes. For a gift recipient whose seed has a passphrase on an
  unkeyed card, the label keeps its only remedy for `export` (a plate from another
  kit or an extra plate in `--keys`).
- **(B) Drop the tail from a no-mk1-plate label (TRACE read literally).** The tail
  needs a sentence in spec §5c *A kit that holds no mk1 plate* (an erratum item, as
  that paragraph is silent today) and a code condition (`bag_label` and the open
  mode's `passphrase_clause` take `no_plate`). The label then holds no `--keys`
  anywhere; a passphrase-seed recipient of an unkeyed every-seat card gets no remedy
  in the label.
- **(C)** Another text for the tail in this case (a product point the builder cannot
  invent).

The builder's reading, for the architect to weigh: (A) follows the spec as written
and keeps the remedy; (B) matches TRACE's letter.

## State and what the answer closes

Done and committed (`8ee5cf65`, golden 6 `e538cb2c`): the code of item 3 (the
`--heir-card` checks and texts for a gift role, the executor target of kind helper,
the bag label, bag line and executor lines by holder word and kit label, the
no-mk1-plate forms of the label, the open recovery line and the heir plate check in
`--root` and later-card runs, the re-mint item, the help), the 6 inline tests, the
golden 6 files (fj1 and fj2 `runs.json`, fj3 `kits.json` with 16 hashes, each put-back
checked), 7 of the 8 rows (every count 1), 8 mutants (all FAIL; scripts in
`/scratch/cache/w14s2-logs/g6`), suite 4435 run / 4434 passed / 1 failed (this row),
fmt, clippy and doc clean.

Owed to the answer (small): (A) the row's one assertion and TRACE L7740's phrase; or
(B) the spec sentence, the tail condition and the row as it stands; then the mutant
of that change, FOLLOWUPS `w14-stage2-build-impact` (3) and (10) closed
(`closed (GREEN 6)`), the gate (`bash scripts/plan-gate-w14-stage2.sh`: expected exit
1 with step 14's four lint lines only, steps 3 and 10 OWED), and the GREEN 6 message
completed with the mutants above. Two corrections the final message should carry:
golden 6's message counts 48 insertions and 48 deletions (the diff is 35 and 35), and
RED 6's message says `w14s2_gift_root_plate_check_runs` failed on "no line ... in
the no-mk1-plate form (left [])": the row looked for an unindented line, but the
check is a closing-checklist item ("  - before sealing dana's bag: ..."), so it
failed on that test defect, not on the old `--keys` form (fixed in `8ee5cf65`).
