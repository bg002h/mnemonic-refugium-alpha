# Whole-diff review: spec PR 32 build (guard horizon, refuse at hand-out)

Reviewer: independent adversarial whole-diff reviewer (read-only).
Scope: `git diff cbb1fac26 7b9fcfb` (RED `c118c7b`, GREEN `c142bff`, log
`7b9fcfb`) in `bg002h/mnemonic-refugium` branch `pr32-build`; toolkit manual
`fdc2c3d` (`docs/manual/src/40-cli-reference/45-mr.md`). Spec at `413a4d9`
(`git diff 384a9a1d3 413a4d935`), status entry "Owner ruling on how far
`create` checks" (spec L3487-3534) and its Build impact (1)-(6).

## What I checked, and what I ran

- Every hunk of `guard.rs`, `eval.rs`, `kits.rs`, `create.rs`,
  `create/policy.rs`, `upgrade.rs`, the corpus files, the changed tests and
  the new `pr32_guard_horizon.rs` (both crates), against spec §6 "Rows keep
  the order of paths" (L9333-9356), "How far `create` checks"
  (L9389-9443), §7 `create` kit notes (L11192-11209), §7a step (2)
  (L13432-13440).
- Ran (target `target32`, no `--release`): mr-codec `pr32_guard_horizon`
  (8/8), `pe_items` (5/5), `m9_guard` (87/87), `m9_cost` (10/10, vector
  drift gate); mr-cli `pr32_guard_horizon` (10/10), `pe_items` (1/1, CLI
  snapshot), `m11_member` (80/80), `m13b_upgrade_guard` (33/33),
  `flag_coverage` (3/3), `m13a_fold_r5` (22/22, single-writer scan),
  `m1_cli` (6/6, corpus drift gate), and the two changed `jf3` rows (2/2).
  `cargo fmt --check` and `cargo clippy --locked --all-targets -D warnings`
  clean. The mr-cli rows drive the real `mr` binary (`create`, `upgrade`,
  `member`, `address`); `mr create --help` / `mr upgrade --help` checked
  against the manual rows.
- The binary probes went through the CLI tests because a custom card needs
  seed-derived key records. For the safety property I compared `create`'s
  path with the hand-out path in the library, below.

## Claims verified

- **The cap.** `sweep_cap` = max(e_f, `e_hi(ev, tip, 2·horizon)`);
  `swept_epochs` = min(E_s, cap). `e_hi` is the same function `export` uses
  (guard.rs:2002): per kind, the first epoch whose D_k lies beyond tip +
  horizon + 180 days (`horizon_blocks` at 58,440 blocks a year = 9
  min/block; `MARGIN_BLOCKS` 28,800 = 180 days at 9 min), the max over both
  kinds, capped at the set's last epoch. That matches spec L9400-9405.
  `horizon_years` comes from the card's horizon field, else 10
  (create.rs:1684). Hand arithmetic agrees with the tests: tip 900,000 →
  ⌊837,600/52,560⌋+1 = 16; tip 1,000,000 → 18; tip 1,265,000 → 23.
- **The "about 23 to 24 years" gloss is wrong, as the implementer says.**
  D(18) is 1,206,080 blocks past tip 1,000,000. At §6's 9 min a block
  (L9633-9636, `DATE_SECONDS_PER_BLOCK`) that is 651,283,200 s = 20.64
  years (2050-11-05 from 2030-03-17). In general the date is 2h + 180 d + [0,
  Δ) = 20.5 to 21.4 years. "23 to 24" only comes out if 1,197,600+ blocks
  are dated at 10 min. The code follows the normative "dated from the run's
  tip as §6 dates heights", so the error is in the spec text (see M-1).
- **The 100,000-epoch refusal still looks at E_s.** `swept_epochs` calls
  `row_range` (which refuses above `MAX_GUARD_EPOCHS` on E_s) before it
  applies the cap. Tested (`pr32_guard_range_refusal_looks_at_es`, Δ =
  4,000).
- **The marked open test runs at full range.** `open_verdict` still uses
  `row_epochs` (guard.rs:1029). Tested ("epochs 0-9488").
- **The memo key** (eval.rs `ReorderKey`) covers every `Ctx` field (tip
  height/time, lead blocks/seconds, verb, horizon, flag) plus slot and mark.
  The swept range depends only on these and on the evaluator's rows, which
  clones share. No stale memo hit across contexts is possible. The kit
  note's `reorder_epochs` reads the same memo entry (marked = false) as its
  verdict.
- **Library callers.** `Ctx` has no `Default`. The only constructions are
  `create.rs:1704` (create and upgrade), the corpus files and tests.
  `swept_epochs` has only two callers, `reorder_verdict_uncached` and
  `lockup_window_verdict`. Those two run only from `create/policy.rs`, the
  kit notes (`kits.rs`, whose `KitCard` gets `create`'s own `ctx`,
  create.rs:2250) and the corpus. `decode`, `verify`, `describe`, `export`
  and the consent-bit warning (`open_somewhere`,
  `unneeded_consent_warning`) never reach the capped functions. Hand-out
  (`handout::checks`) uses `reorder_handout` and `lockup_window`, which take
  no `Ctx`. No library caller now checks less than the spec requires.
- **Safety property (no hand-out past the cap goes untested).** Hand-out
  calls `reorder_at(ev, e, s, tip, lead)` over the same `handout_range` that
  `create` sweeps, for every unmarked row 1+ (handout.rs:96-99), in both
  `member` and `address`. It now refuses whenever `inv` is non-empty,
  whether the inversion holds at the tip or only later. So every inversion
  `create` would have refused at epoch e is refused at e's hand-out unless
  the user gives `--reorder-slot`. The only exception is deposits that
  precede the hand-out tip, which can no longer happen. A marked row only
  warns, but it only warns at `create` as well (the mark is the consent), so
  nothing is lost. `--for-spend` turns the refusal into a warning, as the
  spec says. I found no later-deposit inversion past the cap that is missed
  at hand-out.
- **Hand-out texts** match the spec byte for byte. The refusal is header +
  inversions + "the order of paths inverts for a deposit after <date>: give
  `--reorder-slot` to hand it out" + why + override. Under the flag it
  prints "deposit before <date> or the order inverts" and not the refusal
  line. An at-tip inversion prints first "the order of paths is already
  inverted for a deposit now: the <keys> path opens before the <keys>
  path". Marked rows are unchanged.
- **Kit notes.** The text is byte-exact: "at epochs <ranges> the order of
  paths changes, and a hand-out there needs `--reorder-slot`", ", checked
  to epoch <c>; a later epoch is checked at hand-out, which may then need
  `--reorder-slot`", and the lock-up suffix. The "now" test (does the
  hand-out at the first receivable epoch refuse) is right. It is computed
  only when the capped sweep refuses, and that is sound because the sweep
  always includes e_f.
- **"20-289/283" texts.** At tip 499,980,000, tip + 1,197,600 lies past
  height 500,000,000, so `e_hi` returns `kind_last_epoch` ≥ E_s and the cap
  does not bind. The spec's build list is wrong to name these texts, as the
  implementer says.
- **Vector.** Only the two `create_verdict` lines changed. The drift gates
  (`m9_cost`, `m1_cli`) pass.
- **TRACE.** 18 rows (A 3, P 5, O 6, W 2, F 2). Every row name matches a
  test function. The per-phase deltas (M9 +8, M11 +2, M13a +7, M13b +1)
  match the table.
- **Flags.** `--check-all-epochs` appears in the synopses, `flag_coverage`
  (53/53, 184 live), `--help`, and the manual rows of `create` and
  `upgrade`. The help text is identical in all of them.
- **Secrets.** The new strings are key labels (@j), epochs and dates. Debug
  and error text gain no secret. The single-writer scan
  (`m13a_fold_r5`) passes, and the diff touches no writer.
- **PE.** `pe_create_height_table_output_unchanged` now passes
  `--check-all-epochs` and its snapshots did not change. That also shows
  the flag restores the pre-PR-32 sweep exactly. The library PE rows use a
  `--check-all-epochs` context, and `long_sweep` asserts at least 256 swept
  epochs, so they still exercise the multi-chunk split meaningfully.

## Critical

None.

## Important

None.

## Minor

**M-1. The spec's "about 23 to 24 years" gloss contradicts its own dating
rule.** The code is right; the spec text needs an erratum.
- **Where:** spec L9425-9429. Code: `guard.rs` `checked_line` /
  `earliest_deadline_date`.
- **What:** the spec says the checked-to date "lies about 23 to 24 years
  out, since §7 converts the two horizons and the 180-day margin at 9
  minutes a block". The dating rule it invokes ("as §6 dates heights",
  L9633: 9 min a block) gives 20.5 to 21.4 years. The tests pin
  2050-11-05, 20.6 years from a 2030-03-17 tip.
- **Failure scenario:** a reader or the manual's next edit quotes "23 to 24
  years" while the tool prints a date about 21 years out, and someone "fixes"
  the code to 10-min dating, which would make the date err late, against
  §6's "errs early".
- **Status:** logged in FOLLOWUPS `mr-spec-pr32-build-defaults` item (1) for
  the spec thread. Keep it open until the spec text changes.

**M-2. The manual's reading of §7a step (2) drops "never to slot 0".**
- **Where:** toolkit `fdc2c3d`, `45-mr.md` (`mr member`'s new reorder
  paragraph: "…or move the funds by "Moving to a new set" (spec §7a step
  (2))"). Spec L13435-13438: "move the funds by "Moving to a new set"
  (below), **never to slot 0**, as for every other refusal here (owner
  ruling 2026-09-28)".
- **What:** the manual paraphrases the new remedy and cites §7a step (2),
  but leaves out the owner-ruled prohibition. No other place in the manual
  says it either (grep for "slot 0" + "never" finds nothing).
- **Failure scenario:** a user refused at a hand-out past the cap reads only
  the manual and moves the funds to slot 0 of the same set, which the owner
  ruled out.
- **Fix:** add ", never to slot 0" to that sentence.

**M-3. Two TRACE rows still state the superseded rule while their tests now
assert the opposite.**
- **Where:** `design/TRACE_mr_v0_1.md` L3943
  (`jf3_r1_kit_note_reorder_only_warns_until_it_has_changed_at_the_tip`:
  "`--reorder-slot` named among the needs only when the order has changed
  at the tip") and L3960 (`jf3_r2_kit_note_later_reorder_alone_is_not_called_no_consent`,
  which quotes the retired "the order of paths changes later, and a
  hand-out only warns of that…" wording). Spec now L11192-11201.
- **What:** the build log (L4569-4572) says the rows "keep their names,
  their subject now the spec PR 32 rule", but the rows' Quote and Rule
  cells were not updated. TRACE is "one spec rule = one test row", and
  these two rows now trace a rule the spec no longer has.
- **Failure scenario:** a later audit by TRACE quote finds the old wording
  "covered" and concludes the retired behaviour is still specified and
  tested. Or a phase gate that greps quotes against the spec flags a dead
  quote.
- **Fix:** rewrite the two rows' line, quote and rule to the PR 32 text
  (or mark them "changed by spec PR 32, see log").

## Nit

**N-1.** No PE row runs the default (capped) sweep at several thread counts.
Every library PE row uses `check_all_epochs: true`
(`crates/mr-codec/tests/pe_items.rs` `ctx`), and the CLI snapshot passes
`--check-all-epochs`. The cap is computed before the parallel region and the
same `par::try_for_each_ordered` runs over a shorter list, so the risk is
low. At small Δ (for example 4,000 blocks, cap about 300) the capped sweep
does split across threads. One `same_at_every_count` over a capped context
long enough to split would pin it.

**N-2.** `pr32_guard_check_all_epochs_noop_warning` and its CLI twin test
the no-op warning on an epoch-less card and on a card of slot 0 alone. They
do not test the spec's other named case (L9439-9441), a card whose only kind
is time, where the cap never binds because e₂ reaches E_s past 2038. That
path goes through `e_hi`'s time branch, which no PR 32 row exercises.

**N-3.** The checked-to line is pushed only after the whole per-slot loop
(`create/policy.rs` after L164), so a run that refuses (for example the
reorder refusal over "epochs 0-18") never says the range was capped. The
refusal text shows "epochs 0-18" with nothing marking 18 as the cap rather
than E_s. The spec's "when the cap stops some row … print" does not settle
refused runs, and the other informational lines behave the same way, so
this is consistent. It might deserve a line in FOLLOWUPS item (1).

**N-4.** The lock-up suffix condition is `is_lockup && !window_needed`
(`kits.rs` `handout_consents`), meaning "the window passed at `create`".
The spec says "on a lock-up row created without `--lockup-no-window`"
(L11205). When `--lockup-no-window` was given but this row did not need it,
the build still adds the suffix. That is arguably the more useful reading,
since the card does not record the flag. It is logged as *default* (7), but
the difference from the literal spec text is not spelled out there.

**N-5.** The regenerated vector `m9_guard_vec_long_sleep_shift_reorder.json`
records tip, lead, axis and row, but not the horizon or `check_all_epochs`
that its `create_verdict` now depends on. A re-implementer can infer the
default from the absent horizon field, but an explicit `"horizon_years": 10,
"check_all_epochs": false` would make the vector self-describing.

**N-6.** `jf3_r1_kit_note_reorder_only_warns_until_it_has_changed_at_the_tip`
now asserts that the note names `--reorder-slot` and that no "only warns"
text appears, the opposite of its name. Keeping the name is documented,
but it misleads the next reader. This is a companion to M-3.

**N-7.** The at-tip line for a *removal* reads "the @1 path opens before the
@0 path", though the @0 path no longer exists at that member (*default* (4)
in FOLLOWUPS). It is understandable in context. Something like "the @1 path
now opens first; the row removed the @0 path" would say it exactly. This is
for the spec thread.

## Verdict

GREEN (0 C / 0 I): C 0 / I 0 / M 3 / N 7
