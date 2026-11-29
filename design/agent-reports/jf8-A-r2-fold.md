# JF8 Part A review r2 fold, with spec PR 64 items (1) and (7)

This is the implementer's report for the fold of
`agent-reports/whole-diff-mr-JF8-A-r2.md` (C=0 I=1 M=1 N=4). It also
adopts spec PR 64's final texts for items (1) (R8-1) and (7) (R8-11), from
origin/master `9dc47c4f`. Errata: E58 "Part A: review r2 fold and PR 64
items (1), (7)". TRACE: "JF8 Part A review r2 fold".

**Spec conflict: none.** PR 64 attaches the digest check to the kit
notes' re-mint note. Every re-mint reads that note, whichever reading it
follows, so the check is not tied to one reading. The build prints that
note. It also adds the check in two places PR 64's texts lack: at the end
of the plate lead, and at the end of the tie refusals. Both are recorded
as spec-thread items. See I-1.

## Shas (local, not pushed)

Refugium: worktree `mnemonic-refugium-jf7i`, branch `jf8`, on `1c597ab3`.

| sha | what |
|---|---|
| `34540a08` | RED: 17 `jf8_a_r2_` rows |
| `d2fe24e7` | GREEN: PR 64 (1), (7); I-1, M-1, N-1, N-4; 3 vectors and 12 snapshots re-pinned |
| `90f109a5` | docs: E58, TRACE, FOLLOWUPS |
| this report's commit | the report |

Toolkit: worktree `tk-worktrees/jf7i`, branch
`claude/project-thread-o0042a`, on `612f9ffd`.
- `956e38c5`: the manual, `45-mr.md`.
- `make lint` with `MR_BIN` set to this branch's `mr`: exit 0.

## Gate and Core

Final run, on `90f109a5`:
- **`mr-gate`** (captured once): exit 0. fmt, nextest, doctest, clippy,
  rustdoc and vendor all exit 0. nextest: **3187 run, 3187 passed, 31
  skipped** (was 3170).
- **Core rows** (`scripts/regtest-spend/run.sh …bitcoind-31.1/bin`): exit
  0, **31 run, 31 passed**.
- **JF8 TRACE rows**, by exact name: 37 OR-ed, **37 run, 37 passed**.
  TRACE's 37 JF8 names equal the 37 `jf8_r8_*` and `jf8_a_*` test fns
  (`diff` is empty).
- **Counts table**, re-summed by script: JF8 is 37, the Total is **2509**
  (P 905).
- **Vectors.** `mr vectors --out DIR` followed by `diff -r` against the
  corpus is identical.
  - Three vectors moved, refusal text only: `m10a_refuse_seat_map_disagrees_seed`,
    `m10a_refuse_word1_vs_seat_map` and `m10a_refuse_word1_vs_seed`.
  - These are in-order library cases, so they are back to their `a7305fdd`
    text. `git diff a7305fdd` on the vectors is empty.
- **Snapshots.** 12 were regenerated with this build: 10 `m13a_fold_r5__*`,
  `gs__create_height31_out` and `pe__create_height8_out`.
  - Each changed exactly one line: the re-mint note's digest clause.
  - The digest in that clause equals the snapshot's own "card digest:"
    line. Both facts were checked by script.

## RED evidence

`34540a08` was run against `1c597ab3`'s code. **17 of 17 failed**, each at
its own assertion. For each row, what the old code printed instead:

- `plate_lead_reads_the_spec_text`: the old lead, "each of these keys is
  an mk1 plate …".
- `one_plate_lead_reads_in_the_singular`: the old singular lead.
- `seed_named_lines_name_the_seed_and_both_readings`, `seat_map_tie_…`,
  `word1_tie_…`, `holder_without_a_role_…`, `swapped_role_pair_…` and
  `mixed_set_…`: the line form "whose seed is given …".
- `record_lead_lines_…`: no check in the record lead. The refusal fired
  before the seeds were read.
- `seat_map_refusal_…` and `word1_refusal_…`: the old refusal texts. These
  rows reach their assertion through a follower that also reads the old
  line form.
- `remint_note_…` and `moved_kit_…`: no digest step in the re-mint note.
- `kit_plates_with_typed_order_map_…` (I-1): no check in the lead.
- `right_map_after_a_wrong_remint_…` (M-1): the refusal lacked "(a map
  from your kit notes …".
- `open_refusal_past_slot_0_…`: "if you are migrating" was printed at
  epoch 7.
- `current_open_row_past_slot_0_…`: "its funds migrate to slot 0" was
  printed at epoch 7.

One RED expectation changed at GREEN. The singular row expected PR 64's
"only once seat @4's own key is moved". `create`'s output relabels "seat
@4" as the stored seat, so it prints "seat @4 (typed @3)", which names the
wrong seat. The build therefore prints "only once typed @4's own key is
moved". This is in E58 item 6 and is a spec-thread item.

## PR 64 text adoption (built → now; the full list is in E58)

1. **Plate lead.** "each of these keys is an mk1 plate at the path of its
   typed number" becomes "these keys are mk1 plates at the paths of their
   typed numbers".
   - The kit line is now quoted 'kit mk1 plate for seat @i (typed @j): …'.
   - The singular lead is worded as PR 64 words it.
   - The kit cause is always printed. The variant without it is gone.
   - The holder cause's digest clause is gone; the check now closes the
     lead (I-1).
   - The lead notes "a given seed names a plate's holder …" and
     "`--seat-map` lists letters in the stored numbering and …" are gone.
2. **Unnamed plate.** "re-mint it at W" becomes "re-mint it at W from the
   key its signer exports there".
3. **Seed-named key**, plate or record.
   - The line now reads "… (seed 4's key, letter D): if heidi (seed D) is
     typed @3, re-mint it at W; if that holder is typed @4, bind it `@4=`".
   - "export it at" replaces "re-mint it at" for a record.
   - With no role listing the letter, it reads "seed D's holder".
   - A bind that would fill one seat twice is now named, with "only once
     typed @4's own key is moved".
4. **Ties.** A tie now reads ", and the seat map puts seed D at stored
   @4, typed @3", or ", and `--word1` ties seed D to typed @4, stored @3".
   - The reading the tie gives is marked "(as the tie reads)".
   - The other reading is marked "(if the tie counts the seats in the
     other order)".
   - The third reading is gone: a tie at neither seat no longer adds "(…),
     re-mint it at P and bind it `@k=`".
5. **Records and mixed sets.** E56's record lead now waits for the seeds,
   as §7 `create`'s order of the run says. Its seed-named lines use the
   form in 3.
6. **`SeatMapDisagreesSeed` and `Word1Disagrees`**, on an out-of-order
   template, use §4's form: "seat i (typed @j): …: either the map counts
   the seats in the other order (`mr units` prints both), or the key bound
   here belongs at typed @x, where the map puts letter L: bind it there (a
   map from your kit notes is in the stored order already)".
   - The `--word1` form is "either `--word1 @j` counts …, or the key bound
     here belongs at typed @x: bind it there".
   - Against the map, it reads "either `--word1 @j` or the map counts …".
   - The ready-made map ("so read, it is `--seat-map …`") is gone.
   - On an in-order template, the refusals keep their pre-E58 text.
7. **Re-mint note.** It now includes "…, set id S; check the re-minted
   card with `mr verify MR1_CARD --network <net> --digest <d>` before you
   use it: <d> is this kit's digest, never the one the re-mint itself
   prints)".
   - `create` and `upgrade` both print it. On a move, `<d>` is the new
     card's digest.
8. **PR 64 (7).**
   - Past E_0, `address`'s open refusal prints no migrating lines and no
     rows.
   - Past E_0, `current`'s open line reads "slot s is an open row at epoch
     E, and slot 0 has no member here: move this row's funds to a new set
     (§7a 'Moving to a new set')".

Spec-thread items (in FOLLOWUPS `mr-journeys-rerun-fixlist-r8`):
- (a) the lead's and the tie refusals' check, which goes beyond PR 64's
  texts;
- (b) "typed @j′" printed in place of "seat @j′";
- (c) the out-of-order form of `--word1` against the map, which PR 64
  names but does not spell out.

## Finding → change

| finding | change |
|---|---|
| I-1 | PR 64's re-mint note digest step is built. Every plate lead, and every record lead that names two readings, closes with "whichever reading you follow, check the card it mints: in a re-mint, by `mr verify --digest` with the card's digest from the kit notes, never the one the re-mint prints; in a first `create`, by the role table against your own plan; ". E58's r1 bullet 4 and "Why not (b)" are corrected. The manual is corrected to what the binary prints. Rows: `jf8_a_r2_kit_plates_with_typed_order_map_carry_the_digest_check` (the review's row) and `jf8_a_r2_remint_note_names_the_digest_check`. |
| M-1 | The tie refusals offer no map. Both causes have equal weight, and each ends "; whichever it is, check the card the corrected run mints: …". Rows: `jf8_a_r2_right_map_after_a_wrong_remint_offers_no_ready_map`, `…_seat_map_refusal_…` and `…_word1_refusal_…`. |
| N-1 | The `create.rs` comments that said `--word1` seats a plate are corrected. |
| N-2 | The manual's spans are rewritten. No span ends in a backtick (checked by script). |
| N-3 | Folded partly. The tie refusals' whole texts moved from `error.rs`'s heads into `seating::map_refusal` and `word1_refusal`, so two places remain: `platelead::text` and those two functions. The codec cannot call the CLI. |
| N-4 | The check names the first-`create` case: the role table against your own plan. |

## Advice lens

**Template and fixtures.** The run used J2's template and its honest card,
with stored order typed @1, @2, @0, @4, @3. It ran as a temporary ignored
test, not committed, at `d2fe24e7`'s binary.

**How each reading was followed.** Every first plate refusal was followed
literally, through all 32 combinations of each line's two readings:
- A re-mint was minted at the printed path from that holder's seed.
- A bind was rebound at the printed number.

**Second round.** When a mint was refused by a tie, both printed causes
were followed once more:
- the map or `--word1` reordered: the map read in the other order, or
  `--word1` renumbered;
- the key rebound: the refused seat's key swapped to the printed "typed
  @x".

**Checks on each card.** Every minted card was checked with `mr verify
--seeds <all five>` and `mr verify --digest <honest digest>`.

**Inputs covered.**
- `kit-by-stored` = `mr`'s kit plates bound by their stored number.
- `kit-by-typed` = the honest binding.
- `holder-typed` = holder-minted plates at their typed numbers' paths.
- Seeds: none, the heirs', the co-signers', all.
- `map-stored` = `--seat-map` right (stored order).
- `map-typed` = `--seat-map` in typed order.
- `w1-typed` / `w1-stored` = `--word1` numbered by typed or stored seat.

**Reading the first-run column.** "Names `--digest`" means that text
carries the check.

| plates as bound | seeds | input | first run | the true reading followed | endpoints | honest | wrong keys | wrong letters only | wrong passing `verify --seeds` | wrong passing `--digest` |
|---|---|---|---|---|---|---|---|---|---|---|
| holder-typed | all | map-stored | plate lead (names `--digest`) | honest | 38 | 1 | 0 | 0 | 0 | 0 |
| holder-typed | all | map-typed | plate lead (names `--digest`) | map-refusal → map/`--word1` reordered: honest; key rebound: letter/key refusal | 38 | 1 | 1 | 0 | 1 | 0 |
| holder-typed | all | nomap | plate lead (names `--digest`) | honest | 32 | 1 | 3 | 0 | 3 | 0 |
| holder-typed | all | w1-stored | plate lead (names `--digest`) | word1-refusal → map/`--word1` reordered: honest; key rebound: letter/key refusal | 40 | 1 | 0 | 0 | 0 | 0 |
| holder-typed | all | w1-typed | plate lead (names `--digest`) | honest | 38 | 1 | 1 | 0 | 1 | 0 |
| holder-typed | cosigners | map-stored | plate lead (names `--digest`) | honest | 36 | 1 | 1 | 0 | 0 | 0 |
| holder-typed | cosigners | map-typed | plate lead (names `--digest`) | map-refusal → map/`--word1` reordered: honest; key rebound: letter/key refusal | 36 | 1 | 3 | 0 | 1 | 0 |
| holder-typed | cosigners | nomap | plate lead (names `--digest`) | letter/key refusal | 32 | 0 | 0 | 0 | 0 | 0 |
| holder-typed | cosigners | w1-stored | plate lead (names `--digest`) | word1-refusal → map/`--word1` reordered: honest; key rebound: letter/key refusal | 40 | 1 | 1 | 0 | 0 | 0 |
| holder-typed | cosigners | w1-typed | plate lead (names `--digest`) | honest | 36 | 1 | 3 | 0 | 1 | 0 |
| holder-typed | heirs | map-stored | plate lead (names `--digest`) | honest | 36 | 1 | 3 | 0 | 0 | 0 |
| holder-typed | heirs | map-typed | plate lead (names `--digest`) | map-refusal → map/`--word1` reordered: honest; key rebound: plate-lead | 36 | 1 | 3 | 0 | 1 | 0 |
| holder-typed | heirs | nomap | plate lead (names `--digest`) | letter/key refusal | 32 | 0 | 0 | 0 | 0 | 0 |
| holder-typed | heirs | w1-stored | plate lead (names `--digest`) | word1-refusal → map/`--word1` reordered: honest; key rebound: plate-lead | 36 | 1 | 3 | 0 | 0 | 0 |
| holder-typed | heirs | w1-typed | plate lead (names `--digest`) | honest | 36 | 1 | 3 | 0 | 1 | 0 |
| holder-typed | none | map-stored | plate lead (names `--digest`) | honest | 32 | 1 | 3 | 0 | 0 | 0 |
| holder-typed | none | map-typed | plate lead (names `--digest`) | wrong-letters-only | 32 | 0 | 3 | 1 | 1 | 0 |
| holder-typed | none | nomap | plate lead (names `--digest`) | letter/key refusal | 32 | 0 | 0 | 0 | 0 | 0 |
| holder-typed | none | w1-stored | plate lead (names `--digest`) | wrong-letters-only | 32 | 0 | 3 | 1 | 0 | 0 |
| holder-typed | none | w1-typed | plate lead (names `--digest`) | honest | 32 | 1 | 3 | 0 | 0 | 0 |
| kit-by-stored | all | map-stored | plate lead (names `--digest`) | honest | 38 | 1 | 1 | 0 | 1 | 0 |
| kit-by-stored | all | map-typed | plate lead (names `--digest`) | map-refusal → map/`--word1` reordered: honest; key rebound: letter/key refusal | 40 | 1 | 0 | 0 | 0 | 0 |
| kit-by-stored | all | nomap | plate lead (names `--digest`) | honest | 32 | 1 | 3 | 0 | 3 | 0 |
| kit-by-stored | all | w1-stored | plate lead (names `--digest`) | word1-refusal → map/`--word1` reordered: honest; key rebound: letter/key refusal | 38 | 1 | 1 | 0 | 1 | 0 |
| kit-by-stored | all | w1-typed | plate lead (names `--digest`) | honest | 38 | 1 | 0 | 0 | 0 | 0 |
| kit-by-stored | cosigners | map-stored | plate lead (names `--digest`) | honest | 36 | 1 | 3 | 0 | 1 | 0 |
| kit-by-stored | cosigners | map-typed | plate lead (names `--digest`) | map-refusal → map/`--word1` reordered: honest; key rebound: letter/key refusal | 40 | 1 | 1 | 0 | 0 | 0 |
| kit-by-stored | cosigners | nomap | plate lead (names `--digest`) | letter/key refusal | 32 | 0 | 0 | 0 | 0 | 0 |
| kit-by-stored | cosigners | w1-stored | plate lead (names `--digest`) | word1-refusal → map/`--word1` reordered: honest; key rebound: letter/key refusal | 36 | 1 | 3 | 0 | 1 | 0 |
| kit-by-stored | cosigners | w1-typed | plate lead (names `--digest`) | honest | 36 | 1 | 1 | 0 | 0 | 0 |
| kit-by-stored | heirs | map-stored | plate lead (names `--digest`) | honest | 36 | 1 | 3 | 0 | 1 | 0 |
| kit-by-stored | heirs | map-typed | plate lead (names `--digest`) | map-refusal → map/`--word1` reordered: honest; key rebound: plate-lead | 36 | 1 | 3 | 0 | 0 | 0 |
| kit-by-stored | heirs | nomap | plate lead (names `--digest`) | letter/key refusal | 32 | 0 | 0 | 0 | 0 | 0 |
| kit-by-stored | heirs | w1-stored | plate lead (names `--digest`) | word1-refusal → map/`--word1` reordered: honest; key rebound: plate-lead | 36 | 1 | 3 | 0 | 1 | 0 |
| kit-by-stored | heirs | w1-typed | plate lead (names `--digest`) | honest | 36 | 1 | 3 | 0 | 0 | 0 |
| kit-by-stored | none | map-stored | plate lead (names `--digest`) | honest | 32 | 1 | 3 | 0 | 0 | 0 |
| kit-by-stored | none | map-typed | plate lead (names `--digest`) | wrong-letters-only | 32 | 0 | 3 | 1 | 0 | 0 |
| kit-by-stored | none | nomap | plate lead (names `--digest`) | letter/key refusal | 32 | 0 | 0 | 0 | 0 | 0 |
| kit-by-stored | none | w1-stored | plate lead (names `--digest`) | wrong-letters-only | 32 | 0 | 3 | 1 | 1 | 0 |
| kit-by-stored | none | w1-typed | plate lead (names `--digest`) | honest | 32 | 1 | 3 | 0 | 0 | 0 |
| kit-by-typed | all | map-stored | honest | — | 1 | 1 | 0 | 0 | 0 | 0 |
| kit-by-typed | all | map-typed | map refusal (names `--digest`) | — | 1 | 0 | 0 | 0 | 0 | 0 |
| kit-by-typed | all | nomap | honest | — | 1 | 1 | 0 | 0 | 0 | 0 |
| kit-by-typed | all | w1-stored | `--word1` refusal (names `--digest`) | — | 1 | 0 | 0 | 0 | 0 | 0 |
| kit-by-typed | all | w1-typed | honest | — | 1 | 1 | 0 | 0 | 0 | 0 |
| kit-by-typed | cosigners | map-stored | honest | — | 1 | 1 | 0 | 0 | 0 | 0 |
| kit-by-typed | cosigners | map-typed | map refusal (names `--digest`) | — | 1 | 0 | 0 | 0 | 0 | 0 |
| kit-by-typed | cosigners | nomap | letter/key refusal | — | 1 | 0 | 0 | 0 | 0 | 0 |
| kit-by-typed | cosigners | w1-stored | `--word1` refusal (names `--digest`) | — | 1 | 0 | 0 | 0 | 0 | 0 |
| kit-by-typed | cosigners | w1-typed | honest | — | 1 | 1 | 0 | 0 | 0 | 0 |
| kit-by-typed | heirs | map-stored | honest | — | 1 | 1 | 0 | 0 | 0 | 0 |
| kit-by-typed | heirs | map-typed | map refusal (names `--digest`) | — | 1 | 0 | 0 | 0 | 0 | 0 |
| kit-by-typed | heirs | nomap | letter/key refusal | — | 1 | 0 | 0 | 0 | 0 | 0 |
| kit-by-typed | heirs | w1-stored | `--word1` refusal (names `--digest`) | — | 1 | 0 | 0 | 0 | 0 | 0 |
| kit-by-typed | heirs | w1-typed | honest | — | 1 | 1 | 0 | 0 | 0 | 0 |
| kit-by-typed | none | map-stored | honest | — | 1 | 1 | 0 | 0 | 0 | 0 |
| kit-by-typed | none | map-typed | wrong-letters-only | — | 1 | 0 | 0 | 1 | 0 | 0 |
| kit-by-typed | none | nomap | letter/key refusal | — | 1 | 0 | 0 | 0 | 0 | 0 |
| kit-by-typed | none | w1-stored | wrong-letters-only | — | 1 | 0 | 0 | 1 | 0 | 0 |
| kit-by-typed | none | w1-typed | honest | — | 1 | 1 | 0 | 0 | 0 | 0 |
| **total** | | | | | **1424** | **39** | **74** | **6** | **20** | **0** |

**Results.**

- **No wrong card passes `mr verify --digest`.** Of 1,424 endpoints, 80
  are wrong cards. 20 of them pass `verify --seeds` and none passes
  `--digest`.
- **The true reading never gives a wrong-key card.** Following the true
  reading literally gives one of three outcomes:
  - the honest card (18 cases);
  - a tie refusal whose true cause, the input reordered, then gives the
    honest card (12);
  - a letter refusal (6: no tie and too few seeds).
- **Four true paths end in a wrong-letters-only card.** In each, there
  were no seeds and the map was in typed order or `--word1` was
  stored-numbered.
  - The keys and set id are the honest ones; only the letters are wrong.
  - This is the review's pre-existing "wrong letters only" class: nothing
    checks a mis-numbered map without a seed.
  - The plate lead those runs printed carries the check, and `--digest`
    refuses each card.
- **Every path that mints passed through a text that names
  `mr verify --digest`**: the plate lead or a tie refusal. There is one
  exception, below.
  - The letter and no-key refusals do not name `--digest`, but no card is
    minted on those paths.
  - **The exception** is `kit-by-typed` with no seeds and a mis-numbered
    map or `--word1`. It mints wrong letters with no refusal, so no check
    is printed on that run. It is pre-existing §4 exposure (a)/(b), not a
    reading of these texts. The kit notes' re-mint note now names the
    check.
- **Shells.** The re-mint note's printed command, `mr verify MR1_CARD
  --network testnet --digest <d>` with the card's strings in place of
  MR1_CARD, was run in four shells: bash, fish, zsh, and dash 0.5.13.5
  (`/nix/store/…-dash-0.5.13.5`; dash is not on PATH).
  - Each exits 0 with the kit's digest and 1 with another.
  - The other printed fragments (`@4=`, `--seat-map A,B,C,D,E`, `--word1
    @1=WORD`) contain no shell metacharacters.

## Notes

- Not done: no independent review of this fold has run.
- The lens harness is not committed. Its output is
  `scratchpad/lens.txt`, the source of the table above.
