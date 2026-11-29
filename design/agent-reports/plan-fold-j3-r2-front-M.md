r2-front-M: 0C/0I/2M/2N

# J3 build plan review r2, slice `front-M`

Plan `design/PLAN_build_fold-j3.md` at `a5c1b21a` (branch `plan/fold-j3`,
base `1ae6382c`). Slice: lines 1-2339 (§1-§5 intro, steps 0-2), 14366-14496
(§6-§8 intro), 14497-16132 (§8.1 D1-D14, §8.2 R100-R106), and the PR's
non-plan diff (`SPEC`, `TRACE`, `FOLLOWUPS`, `WORDING_REVIEW`,
`1ae6382c..a5c1b21a`). Reviewer: Opus. No scratch worktree was made; the
kept replay (`mr-j3-r1fold-replay`, step 12 `2dc2f49c`) was read and its
`mr` run read-only.

## Progress

- Done: every range of the slice read; the non-plan diff read (spec in
  full, FOLLOWUPS in full, WORDING_REVIEW in full, TRACE header, fixtures
  and the 14 M rows; the other 174 TRACE rows' texts belong to the other
  slices' row checks); the audit re-derived by grep on the replay's final
  tree; the r1 fold's front and M items checked; deferred minors listed
  and re-graded. Nothing left.

## Critical / Important

None.

## Minor (one line each)

- M-1 [fold-open] SPEC §5f *`--sibling <mr1>`* (spec diff hunk @@ -23092): "a card of this chain given as `--sibling` changes nothing" is false when that chain card is not also given positionally or with `--card`: `succ.rs` (replay, L95-99) adds every `--sibling` card's letters to `used`, so a retired chain card given only as `--sibling` keeps AT47 off its letters (e.g. the replaced seat's old letter). Fails toward fresher letters (or AT17 when letters run out, which needs a nearly full letter pool too); no wrong card, no failing command. Fix: "...; a card of this chain given as `--sibling` only keeps AT47's letters off the letters it names."
- M-2 [r1-fold] plan §3.2 Q1 (L355, "takes its live base card's hot seat and hot entry, when that card is given") and FOLLOWUPS `mr-fold-j3-plan-open-questions` **What** ("Q1 A (… takes its live base card's hot seat …)") were not updated when the r1 fold's L I-1 rewrote the spec sentence to "its own base card's, else its live base card's" (D19 (a)). No code or row follows from Q1 ("No code change"), and the spec is normative, so the implementer is not misled into a build change; text only.

## Nit (one line each)

- N-1 [r1-fold] WORDING_REVIEW: the heading reads "J3 build plan (J3-W127 to J3-W139)" but the section holds J3-W140, placed before J3-W139.
- N-2 [author] §4.1 (L445-447): "`cargo nextest run --locked -E 'test(/(^|::)fj3_/)'` runs exactly the J3 rows and the capture test": the capture test is `#[ignore]`d, so that filter runs the 188 rows only (step 1.3 runs the capture with `--run-ignored only`).

## Checks run (brief's mandatory checks)

1. **Create-input table.** Plan commands in the slice (step 0, 1.1-1.5,
   step 2's run, the §2 and §4.2 scripts) were run verbatim by the
   coordinator's replay (settled). Holder-facing commands in the non-plan
   diff, checked against the replay's `mr`:
   | Command (where) | Flags checked | Result |
   |---|---|---|
   | line 2a: re-run `mr lost-or-stolen … --sibling <mr1>` | `--sibling <mr1>` on the verb (`mr lost-or-stolen --help`), repeatable, one card per value | present; md1 refused by the card-argument parser (D19 decision) |
   | line 2a: "give it to the command below only" (an md1 card) | `create --sibling` takes md1 cards (create.rs L2165-2167 message) | consistent |
   | (b) Q9: "`mr lost-or-stolen`, given every item that is lost or stolen" | the verb; plain seat items | present |
   | procedure 7 (Q3): `mr member CARD --network NET --shape K --epoch E --slot S --for-spend --seeds … --keys … --height H --time T` | unchanged command; `--shape` only on K ≥ 2 shapes | run by `fj3_proc_page_heir_chain` (step P) |
   | fixtures RV, SK, RVR, OL, ADD0 (`create`) | `--seat-map`, `--keys`, `--role`, `--hot-cold-seed`, `--reorder-slot`, `--lockup-slot`, `--lockup-no-window`, `--accept-deadline`, `--open-slot`, `--addendum-to`, `--no-other-addenda`, `--word1`; `fj1_common::create` adds `--network testnet`, `--no-other-cards-on-these-paths` (no `--sibling`) and the tip, as TRACE's RV command writes them | consistent with TRACE |
2. **Case table, Build impact (13)/(14) (one rule: compare in card seats, evaluate in own seats, print card seats).**
   | Shape | Comparing readers (M-1) | Finished lines (M-2) | Row |
   |---|---|---|---|
   | base shape 0 (identity map) | unchanged | unchanged | whole suite (no golden moves but the J1 guard's `j3/*`) |
   | k ≥ 1 renumbered (RV, SK, RVR, OL) | mapped (`card_seat_map`) | mapped (`in_card_seats`) | the 13 `fj3_member/address/decode/current/export_*` rows |
   | addendum shape 0 (A, ADD0) | `member`/`address` use `CardShape::seats()` = `shape0_mapping` | `create` maps via `shape0_seats`; `decode` via `card_seats()` | `fj3_create_addendum_shape0_lines`, `fj3_decode_addendum_seat_lines`; `member --for-spend` on an addendum: no row, same code path as k ≥ 1 |
   | tree quorum past `MAX_KEY_SETS` | `min_signers_within(s, local, set_to_local)` | — | none (*Not covered*, stated) |
   Audit completeness: every caller of `member_key_sets`, `member_paths`,
   `member_leaf_paths`, `min_signers_within`, `reference_paths`,
   `shape_paths` and every mr-cli call of the `describe::`, `handout::`,
   `guard::unlocked_here_lines` and `cost::cost_lines` printers on the
   replay's final tree maps to an audit line (1-47) or to J3's own
   `lost.rs`; no reader is missing. Prose vs blocks in step 2 (M-1 to
   M-3, D-M1 to D-M9) agree with M1-M43; the deadline-line dedupe in
   M26 keys on "height/time N", which names no seat, so mapping `said`
   does not break it. No undecided cell.
3. **Advice lens.** Line 2a followed literally (re-run with each mr1
   sibling, md1 to `create` only): runs; the hint stops once any
   `--sibling` is given (as its "each such" says). Q9's (b) on a seed
   theft: the verb given the stolen seat item puts that seat in <R>, so
   AT47 prints the successor replacing it (settled Q9 B+). Q3's heir page:
   both step (3) forms lead to a destination §7a allows; the heir's own
   wallet for the both-destinations form. No wrong card, seat binding or
   unrunnable command found.
4. **Run what you print.** Step M adds no printed command; its 14 rows and
   the J1 guard row pin text only (no command to run). The step's 31 of 32
   mutations were run by its author; the survivor (`checks.lines`' map) is
   in §7's gaps.
5. **Deferred minors whose text this PR changed** (re-graded; none is now
   C or I):
   | Entry | Items | Grade |
   |---|---|---|
   | `mr-fold-j3-held-merge-other-holder` | — | Minor (fails closed; "you" wording) |
   | `mr-fold-j3-at46-as-counted` | — | Minor (wording) |
   | `mr-fold-j3-root-made-hot-only-parent` | — | Minor (needless successor whose command runs) |
   | `mr-fold-j3-spec-r1-deferred-minors` | M-3..M-14, N-3..N-5 | Minor each (M-6 "0 days" errs toward urgency; M-12 needless successor; M-13 decided) |
   | `mr-fold-j3-spec-r2-deferred-minors` | M-1..M-7, N-1 | Minor each; M-3 (§7a prose without `--network`) needs a non-main set, so no real holder's card is wrong |
   | `mr-fold-j3-spec-r3-deferred-minors` | M-4..M-6, I-4 note (decided Q9) | Minor; its "step K … built as frozen until the owner rules" line is superseded by Q9 (r1 `front` N-5) |
   | `mr-fold-j3-spec-r4-deferred-minors` | M-2, M-4, N-1 (M-3 decided Q9) | Minor / Nit |
   | `mr-fold-j3-audit-unreached-readers` | two readers | Minor (unreachable; the other a refusal) |
   | `mr-fold-j3-plan-r1-front-deferred-minors` | M-1..M-5, N-1..N-5 | Minor; M-1 still holds: step 2's *Items* says the audit entry "goes `owed-to-build` to `resolved`" with GREEN M, but no block (B1-B24 included) edits it, so a Haiku build stops or leaves it open (fails closed); M-3 now fixed by the r1 fold's `tail` I-1 (§6 names `…/coordinator/status/`) |
   | `mr-fold-j3-plan-r1-M-deferred-minors` | M-1, M-2 | Minor (seats right, order differs; stale tally) |
   | `mr-fold-j3-plan-r1-L-deferred-minors` | M-1..M-5, N-1, N-2 | Minor (M-5: Q1 concerns `--card` addenda, unobservable as §7 says) |
   | `mr-fold-j3-plan-r1-V/OG/S/HK/tail-deferred-minors` | as filed | Minor each; `tail` M-5 (AT66 is partial prose completed by refusals) stays Minor |
   `mr-fold-j3-spec-asides` (status `open`, not `deferred-minor`): A1 and
   A3 unchanged; A2 decided by Q7.
6. **External protocol facts.** `fj3_common::DATE` "2030-03-17" for
   T = 1,900,000,000 recomputed (day 21,990 since the epoch = 2030-03-17).
   No other protocol fact in the slice.

## Outside the slice (Critical only)

None.

## Design concerns (ungraded)

None.
