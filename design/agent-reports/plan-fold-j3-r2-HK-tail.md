r2-HK-tail: 0C/1I/0M/1N

# J3 build plan review r2, slice HK-tail (Steps 8-13, §8.8-§8.10, toolkit T) at `a5c1b21a`

## Progress
- Done. Read Steps 8-13 (9438-14365) prose and every edit block except the snapshot re-pins K6-K17 (each is one fixed insert, applied by the replay), and §8.8 R900-R921 in full. §8.9-§8.10 were read for the rows that run printed commands (`fj3_destination_rule_lines`, `m14_regtest_hot_lost_step4`, `fj3_proc_page_heir_chain`) and skimmed for the rest. Checked against spec §5f *Paths*, *AT48*, "E and S", the checks in order, *Kit notes* and *The hot-device recipe per shape*.
- Machine checks (mine):
  - T10, T11, T14 and T17: every `text` block normalised and checked against the spec. 113 blocks, 0 not in the spec.
  - T11's step order equals the spec's checks 1-8.
  - T11's Synopsis and Flags equal `mr lost-or-stolen --help` on the replay binary.
  - The toolkit's `origin/master` is still `16ba5bbf`, and there is no stale `build/mr-fold-j3-manual` branch.
  - B1-B24: each `<G*>` equals the latest §4.3 home of the rows its FOLLOWUPS line names (24/24, by script).
  - `member --compromised` has no hot-seat precondition, so AT48's `--compromised` on a seed theft on a card with no hot seat prints the destination rule (`member.rs:701`).
  - H-D6's time form equals O's and G's (`abs_text`).
- The scratch worktree `scratch-j3-r2-HK-tail` (at `2dc2f49c`) held a probe and the fix for I-1, measured as stated. It is now removed.

## Create-input table (commands this slice prints)
| Command | Checked against | Result |
|---|---|---|
| AT48 both forms and the older-epoch `mr member … --for-spend [--compromised] …` | `member --help` (positional card, `--shape`, `--seeds…`, `--keys…`, `--seat-check`, `--card`, `--compromised`) | Rows run it filled (H rows R902, R907, R910-R913, R917); KIT_SEAT_CHECKS is never filled by a row (`h_fill` drops it). `--seat-check` exists on `member`, and a flag ends `--keys`' values |
| "E and S"'s `mr export` with every card, and AT72's | prose | text only |
| Destination (a)/(b) `mr address`, `mr lost-or-stolen` | K-D10 | `m14_regtest_hot_lost_step4` runs `address` on the successor (with `--kits-updated`, r2 M-6 Minor) |
| Pages' commands | §8.10 rows | run by `fj3_proc_page_*` (first steps, root stolen, kept as lost, heir), `fj3_proc_ms_encode_runs`; pages seed-stolen, copy and journal print no complete command (text only) |
| Step 11-13 `sh` blocks | gate replay; step 13 dry-run by the r1 fold | run as printed (step 13 status block dry-run) |

## Case tables
- AT48 (`at48_line`): <U> opening now gives no line. Relative gives the first form with the command. Absolute or Both gives the second form plus "Its <path> path opens …" with the command. None gives the second form alone. Then a shortfall gives "With …" ("all of it" on the first form), or, with no shortfall and no opening, AT48_NO_PATH. Each cell is decided and matches §5f. **Except <path>** for a `thresh` with a lock child: see I-1.
- The older-epoch line and "E and S" (once, ordering, `--compromised` per the shape of the line it follows): match §5f (and r1 HK's table).
- Kit lines K2: AT72 when the role is creator and `newer_card_notes`; AT52 when the role is cosigner; AT73 in every kit; in that order, after the rehearsal line. Matches §5f.

## Deferred minors re-graded (text in this slice touched by this PR or the r1 fold)
- r1 tail M-1, M-3 and M-4 (step 13's text, which the r1 fold rewrote around them): each is still Minor. M-3 fails closed. M-1 and M-4 are bookkeeping and CI coverage, and no command fails as printed.
- r1 HK M-1, M-2 and N-1 (step 8): the fold did not change their text, and they stay as filed.
- The spec r1-r4 minors of steps 8 and 9: none re-grades.

## Findings

### I-1 [author] AT48's <path> is a second tree walk that miswords a `thresh` with a lock child; AT43 words the same path differently
- **Where:** plan H1 `h_path_words`/`h_parts` (`design/PLAN_build_fold-j3.md:9673-9741`, the `EBody::Variable` arm prints the thresh's own k over the branches on the path), used by H3 `at48_line` (`:10074-10077`); H-D2 (`:10285-10292`) says "Section G's AT43 <path> must give the same words for the same path ... the lead compares the two". They are not the same: G's AT43 uses step L's `lost::path_key_words` (`gone.rs:48`, `:291` in the replay), which subtracts a lock child from the quorum ("k_rest").
- **Measured** (scratch worktree at step-12 commit `2dc2f49c`, probe row with `two_seats`' args over `template wsh(thresh(2,pk(@0),s:pk(@1),sln:after(1001000)))\nslots none\ndelta-blocks 52560`, the usual decaying-multisig form):
  - `ms1@1 --held @0` (C stolen, B held) prints AT48 "you cannot sweep shape 0 now with the seeds you hold. Its 2 of {B, C} path opens to you at height 1,001,000; then sweep it with `mr member …`." The path that opens to B at 1,001,000 is the lock path, which B signs alone.
  - `--destroyed ms1@1 --destroyed signer@1 --held @0` on the same card prints AT43 "shape 0: frozen until height 1,001,000, then spendable by B (its 1 of {B, C} path)".
- **Failure:** the AT48 line tells a holder that the path opening to them needs 2 of {B, C}. C is the stolen seed, so a holder who takes the words at face value concludes they can never sweep without the thief's key. That is wrong advice on a mainstream template, and one run's AT43 and AT48 word one path two ways. §7 *A path in words* gives one wording for both lines. Plan *Not covered* lists "a thresh of sub-policies"; that disclosure does not make the output right (a wrong result stays I).
- **Fix text (measured):**
  1. In H3 `at48_line`, replace the three lines `let map = shape.card_seat_map();`, `let root = &shape.evaluator().walk().root;` and `let words = |p: &mr_codec::paths::Path| lost_text::h_path_words(root, &p.leaves, &map, letters);` with `let words = |slot: usize, p: &mr_codec::paths::Path| lost::path_key_words(card, k, slot, p);`. Write its three calls as `words(o.slot, &o.path)` (twice) and `words(x.slot, &x.path)`. Drop `let shape = card.shape(k).ok()?;` if it is then unused (clippy).
  2. Delete `h_path_words` and `h_parts` from H1, and change H-D2 to read: "<path> is step L's `lost::path_key_words`, the walk AT43 uses, so AT43 and AT48 word a path alike (a `thresh` with a lock child reads its remaining quorum, '1 of {B, C}')."
  3. Add a leg to `fj3_compute_renumbered_shape` (or a new H row): the fixture above, `ms1@1 --held @0`, AT48 exactly "you cannot sweep shape 0 now with the seeds you hold. Its 1 of {B, C} path opens to you at height 1,001,000; then sweep it with `mr member <strings> --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`."
  - Measured with step 1's change applied in the scratch worktree: the 25 rows `fj3_at48*|fj3_od_*|fj3_om_*|fj3_held_*|fj3_compute_renumbered*` all pass (`26 tests run: 25 passed, 1 failed`, the one failure being the probe's own `panic!`), and AT48 then reads "Its 1 of {B, C} path".

### Minors and Nits
- N-1 [author] `:14235-14237` (T17) and `:12503` (step 12 Items): "`member --compromised --for-spend` prints the destination rule's (b) and (c) lines". Since J3-PLAN-OPEN Q9 B+ it prints a changed header, (a), (b) and (c), as T10's lead says. Stale, and it fails nothing.

## Outside the slice (Critical only)
None.

## Design concern (ungraded)
After I-1's fix, `lost::path_key_words` is the only <path> walk. H-D2's "the lead compares" was a check delegated at plan time and never machine-run. Such hand-offs should be scripted.
