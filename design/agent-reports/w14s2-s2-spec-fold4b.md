# W14S2 S2 spec, fold 4b (STOP 1 settled)

Brief: `coordinator/briefs/w14s2-s2-spec-fold4b.md`. Fold commit `93dc6d5b` on `spec/w14s2-s2` (draft mr#148), on top of `c6f380b8`. Gate output is in that commit's message.

## What changed

Binding points 1-4 of the brief, applied by script with an exact-count assertion per replacement.

1. **Ending of the boundary line (point 1).** `, so \`mr current\` answers epoch <e+1> or later from then on` is now `, so for a coin deposited from then on pass \`--epoch <e+1>\` to \`mr address\``. Sites in `design/SPEC_refugium_mr1.md`: the §16 item 4 create/upgrade template (1), the V example (1), the VS9 and VC60/VC65 reached-form examples (2), and the six boundary rows (6, `stdout-has` lines). The examples use `--epoch 1`. Total 9 examples plus the template: 10 sites.
2. **"or later" paragraph (point 2).** Deleted from `"or later" (S6 as amended by round 2)` up to `` `upgrade` prints the line in the same place``, which is kept.
3. **Endings (point 3).** The paragraph is now `*Ending*` (singular). It names the replaced ending and its replacement, and keeps the slot-0 alternative ", and slot 0 has no later epoch" when e+1 is past slot 0's last valid epoch. The beyond-e_hi ending and its condition are deleted. "No fixture reaches it ... The ending is unrowed." uses the singular. I also dropped "Checked at the run's tip (e_hi only grows with the tip)": the slot-0 condition depends on the card only (§6 validity), so the tip sentence no longer applies. The sentence "so e+1 = 1 is within e_hi" is kept as it was.
4. **Stale quotes outside the four points, changed the same way and listed.**
   - `create`'s hand-out floor sentence: "the boundary line says `current` answers later" becomes "the boundary line says to pass `--epoch <e+1>` to `mr address` for a coin deposited from then on".
   - Build impact (9) and FOLLOWUPS (9): "S21 (item 4's \"no later epoch\" ending whether or not e+1 is beyond e_hi)" becomes "... ending, for e+1 past slot 0's last valid epoch)".
   - Not-rowed list: "item 4's two endings, S21's choice between them included (no fixture: e_hi ≥ 10 at TIP)" becomes "item 4's ending, S21 included (no fixture: see item 4)".
   - Build impact (5) and (7), FOLLOWUPS (5) and (7): "two endings" becomes "ending".
   - E68 item 3: the line text changes as in point 1; its parenthetical "(S6 amended: at `--lead 2y` `current` answers epoch 2)" is removed, since it justified the withdrawn "or later".
   - Gate header comment (`scripts/w14s2-s2-spec-gate.sh`): "item 4's two endings" becomes "item 4's ending".
5. **STOP 1 removed (point 4).** The Status "**Open:**" sentence is removed. The FOLLOWUPS "Open point (fold 4, STOP 1)" bullet is removed.
6. **E68 and lockstep (point 4).** E68 item 3 is reworded. A paragraph "Fold 4b" is appended to E68 saying what was withdrawn. Manual lockstep text: Build impact (5) and FOLLOWUPS (5), both reworded to the one ending.

## Kept on purpose

- `design/SPEC_ERRATA_mr_v0_1.md` E68, the paragraph "S6 and S6/S7's `current` half changed by round 2" still says S6's line "gains 'or later' and its two endings". That is history of round 2; the appended fold 4b paragraph records the withdrawal. Left as is.
- `design/SPEC_refugium_mr1.md` line with "answers epoch <e+1> or later from then on" inside the Ending paragraph: it quotes the replaced ending on purpose.

## Gate

- Default: `gate: 31 rows, 36 fixtures, 0 not as expected (mode today)` rc 0. Same before and after the fold.
- `--built`: `gate: 31 rows, 36 fixtures, 15 not as expected (mode built)` rc 1, the 15 RED rows, as in fold 4.
- `--self-test`: `self-test: 3 of 3 plants caught` rc 0.
- `scripts/trace-quote-check.py` rc 0: 189 allowlisted, 0 new, 0 stale.
- `scripts/trace-runs-check.py` rc 0: 616 misses allowlisted, 0 new, 0 stale.
- `git diff --check` clean.

Not run: `cargo nextest` (no Rust file changed; the gate script changed in a comment only), the run-decision, code-docs and pr-merge checks, vendor-freshness. Fold 4 ran them on the same content and no input they read changed here, except FOLLOWUPS, which lost one bullet.

## Not decided here

Nothing. No STOP: the brief's points fit the spec as written and no contradiction surfaced.

Counts: sites changed 25 (spec 18 as listed above: template 1, examples 9, deletion 1, Ending paragraph 1, hand-out floor 1, Status 1, not-rowed 1, Build impact 3; errata 2; FOLLOWUPS 4; gate header 1); rows changed 6 (`stdout-has` text only), added 0, removed 0; RED 15 / GREEN 16 (31 in all); STOPs 0.
