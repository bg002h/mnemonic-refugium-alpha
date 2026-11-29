r2: 0C/0I/3M/0N
Claude Sonnet 5.5 (claude-sonnet-5-5), reviewer, medium. Scope: git diff 1491c8c4f..547ec5e5d at 547ec5e5d (3a6ca9425 = architect texts, Opus 5.5 medium, transcribed by Haiku 5.5; 547ec5e5d = FOLLOWUPS only, no defect).

## Questions
- I-1 (tie): closed. Item 2 (§17), §6 *Paths* (r45 M-6, "first block-based sub, else first"), the E88 errata line, FOLLOWUPS bi-2 and row `e88_tie_reading_block_lock` all say one thing; reading sites (rows 8, 13), `opens_soon` and the far-lock note take the block-based lock on a tie. I recomputed the row's numbers: after(1801088640) - tip time 1,800,000,000 = 1,088,640 s = 2016 x 540 (epoch 0, so delta_time does not move it): a true tie, "after 2,016 blocks (12 to 16 days)".
- I-2 (row 5): closed. Recomputed the three cases of `e88_far_lock_time_axis_height_sets`: (1) after(1260000)+52,560 = 1,312,560, minus tip 1,000,000 = 312,560 blocks, the time older(4194305) is 512 s so the height sets it; (2) after(1800000000)+87,000,000 - 1,886,500,000 = 500,000 s < 2016 x 540 = 1,088,640 s, block sets it, H = 1,250,000 + 2016 = 1,252,016; (3) tip 1,312,000: height wait 560 x 540 = 302,400 s < older(4259839) = 65,535 x 512 = 33.5 Ms, time sets it, keeps "<date> (<y> years)". Row 5, item 2, item 4 and the errata agree.
- E89: complete. Signature stub (lib_stub.rs:209, doc :1372, wrapper :1379; `finish<T>` takes the Option), API §3.10 (Status, doc comment, step 8 and wrapper, value paragraph, the None paragraph, outcome, step-8 note, Refusals row 8 deleted, test-list cell, TRACE row), §17 Status, *Tests that change* ("beside E89's one ... exactly the 89"), Build impact (3) and (8), FOLLOWUPS bi-7 and bi-5 "five rows", errata E89 all consistent with E88's §17 Status. Nothing else in design/ or scripts/ still says the call refuses no-epoch (grep). Test cell order (AT1 note, then the tip check's warnings, no `mr:` line) follows steps 3 then 6.
- New defects from the fold: three Minors, all from 3a6ca9425 (architect text; Haiku transcribed it faithfully).

## Findings
- M-1 (3a6ca9425, §17 item 3 row 5, SPEC_refugium_mr1.md:38124): "H on the time axis that `after(H)`'s" is ambiguous between the template's H (260,000 in the jf15 example) and the moved H (the test pins moved: 312,560). Fix wording: "H the moved `after()`'s height (the template's plus the shift)".
- M-2 (3a6ca9425, SPEC_refugium_mr1.md:38124 vs the new RED row): row 5 also covers a height-axis path where a block `older(v)` outranks a moved `after(H)` (both block-based: H = tip + v), but no case of `e88_far_lock_time_axis_height_sets` exercises it; a build that keeps H = after's H there passes all three cases. Fix: add a fourth case (after(1260000), older(100000) at tip (1,000,000, ...), shift +52,560: "(block 1,100,000, 100,000 blocks (625 to 764 days))").
- M-3 (3a6ca9425, SPEC_ERRATA_mr_v0_1.md:15816): E89's list of §3.10 parts includes *Its value*, which the fold does not change (and need not). Drop it from the list.

(Design concern, ungraded: §6 *Far locks* still states the old uniform form, already filed as N1/FOLLOWUPS.)

C / I / M / N: 0 / 0 / 3 / 0
