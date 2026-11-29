# W14S2 S2 spec fold 5 (r1 findings; architect ruling on the ending)

Branch `spec/w14s2-s2` (draft mr#148). Fold commit 79d7f4d0 on c5dfc16b. Gate output is in the commit message.

## Applied
Architect `architect-w14s2-s2-r1-ending.md`, all nine items of Q2 and Q3:
- Item 4 template ends `<ending>` (three forms); V example uses form (a) ("before block 423,740, and from block 423,740 on follow `mr current`"); *Ending* paragraph rewritten with the text given; *Reached boundary* texts: VS9 368,620, VC60 and VC65 371,180; "pass `--epoch <e'>`" in the create-line note.
- Item 5: template and examples name paths by keys (`@3`/`@2`, VCR `@1`/`@2`, VX `@3`/`@2` with `--epoch 2`); `<e'>` gains "and e_hi at the tip"; the line keeps "spending path <n>" and says why; Typed paragraph says the typed fields keep item 2's numbers.
- Rows: six boundary rows re-texted (V/VL/VEB 423,740; VS9 368,620; VC60/VC65 371,180); the two `current_*_warns` rows re-texted by keys; the two GREEN `current` guards' `stderr-lacks-part: if spending path` became `if path @` (the old text would have passed vacuously after the rename).
- New: fixtures VX, CARD_VX; RED `w14s2s2_boundary_create_line_skips_passed_epochs`; GREEN `w14s2s2_boundary_skip_advice_address_runs` (architect's text: `mr: ` check only).
- E68 items 3 and 4 (ending struck, keys, e_hi), "Fold 4b" paragraph (kept, r1 paragraph appended, s1 N-5 wording); Build impact (2)(4)(5)(7)(8)(9) and FOLLOWUPS likewise; Coverage (VX mapping, endings (b) and (c) under Not rowed, s1 M-3's two stale "or later" clauses removed).

Review s2: I1 (Build impact (4) and FOLLOWUPS (4) rewritten, 13 rows marked (P)); I3 (`w14s2s2_boundary_advice_address_runs`, `w14s2s2_current_advice_address_runs`; gate header names the coverage); I4 (`w14s2s2_current_skips_passed_epochs` RED, fixture VX).

## Same thing from both sources (kept one)
- VX advice run: architect's `w14s2s2_boundary_skip_advice_address_runs` kept; s2 I4's `w14s2s2_current_skips_advice_address_runs` (same command, same output) dropped. Coverage maps the one row to both the create ending and the `current` warning.
- VX create RED row: architect's and s2 I2's are one row (architect's ending text).
- s1 I-1 = s2 I2: settled by the architect; one fix.

## Readings (not STOPs; the inputs decide them)
- I1's fix text lists "the advice-run row(s) of I3" among the printed rows; I listed all 13 (ten text rows + three advice-run rows) as (P). If the coordinator wants the three advice-run rows "not printed", drop them from Build impact (4) and FOLLOWUPS (4).
- The two `current_*_advice` GREEN rows run `mr address` for the epoch that the V AT_B and VCR TIP text prints. The VX row covers both VX texts.

## Checks run
- Gate normal: 36 rows, 38 fixtures, 0 not as expected (rc 0). `--built` (no new build exists): rc 1, exactly the 17 RED rows fail, each only on its own new line. `--self-test`: 3 of 3 plants caught.
- `trace-runs-check` per I1 (scratch TRACE with the 13 rows listed printed, 13 test fns, allowlist with their "runs nothing printed" lines): rc 0, 13 allowlisted, 0 new, 0 stale, 0 unlisted. With an empty allowlist: rc 1, 13 new.
- `mr address --epoch` commands printed by new rows or texts, run on today's `mr`, all rc 0, no `mr:` line: V AT_B e1, VCR TIP e1, VX TIP e2 (the three GREEN rows); VS9, VC60, VC65, VEB, VL TIP e1 (cards from `create`, member (1, 0)).
- `create VX TIP INPUTS`: rc 0, earliest epoch 0, card equals CARD_VX as a string. The architect's B(e) arithmetic was not re-derived; the epoch-move lines themselves need the build.
- Not machine-checked: the `@`-key names in the new warnings (the build prints them; architect measured `current`'s "path @k" lines).

## To file (deferred-minor; not folded)
Architect: Minor: `<keys>` does not separate two paths with the same key set ("opens path @1 no earlier than path @1's after() date"); remedy epoch still right; `older()` lines share the limit.
Review s1 (from its report): M-3 remainder ("What binds it"/Status notes of fold 4b's "or later" withdrawal), N-3, N-4, plus its other Minors and Nits.
Review s2: M1 (CARD_ONE unused), M2 ("member (s, e)" order), M3 (address/item 3 verbs not in Not-rowed), M4, M5, M6, M7 (manual list lacks no-remedy form), M8, M9 (now: endings (b)/(c) unrowed, named), M10, M11, M12, N1.

Counts: sentences changed or added about 40 (diff 190+/79- lines over 4 files); rows removed 0, changed 10, added 5; RED 17 and GREEN 19 (36 rows, 15+16 before); STOPs 0.
