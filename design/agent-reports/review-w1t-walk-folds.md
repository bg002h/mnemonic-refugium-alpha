**⚠ walk-folds: 0C/1I/3M/0N**
Claude Sonnet 5.5 (claude-sonnet-5-5), medium

Scope: `git diff e5577517f..6861c242c` (spec, gate, FOLLOWUPS), worktree 6861c242c. Gate re-run once: `spec-gate-w1t: 147 texts, 117 rows, 21 build items, 7 practice cases, 51/51 required tags; 0 miss(es)`.

## Checked and clean
- Q3 digest vectors recomputed with my own script (`/scratch/cache/rvw-dig/d.py`, sha256 over `MNEMSYSW/pub/v1`,0x00,sealed,count,record; record cut from the 241-byte container at 52..52+123, plus R1 for root 1 built from its text): key C `910e 0c53 eca4 876b 816d b27f 09ed bb59` (sealed), unsealed `4481 2205 3e4d d163 dbaa bcec ad90 8b5c`; root 1 `691d 5326 cf64 9e86 73f1 1264 7758 c879`. All equal the spec. The 600k container differs only in the header iteration field, so its public section and digest are the same. The port text matches me 8829885 `pubhash.rs` (label, order, `as u8`, 4-grouping).
- Practice values: BIP-39 list SHA-256 `2f5eed53…`; the 33 rolls and the 66 coins both give `huge eye agree please holiday cotton` (H=1, T=0); the check formula gives positions 1,5 (6 words) and 4,11 (12 words).
- ST-PF-22..27 widths: all 3 rows at W=80 (<=5); ST-T-13/14/15 lengths 114/61/45 (+ST-T-05 = 80) are right. ST-PL-21 wraps at 53 as the row says. `me sysw show` exists at 8829885. T5/T7 route (ST-END-13..15, ST-CL-02, ST-START-12) is consistent with the rulings and the fact-check cited; no stale `--keys`/ST-END-06..11 references remain.
- STOP-T8 author choices 1-10: choices 2 (`plates password` alone), 3, 6, 7, 8, 10 accepted. Choices 4/5 produce I-1 below.

## Important
**I-1 [fold T6/T7/BYO 52e5333ea, doubled by fold T8 83873e602 ST-PF-26] ST-PW-08 has no place on screen, and ST-PF-25 and ST-PF-26 both claim it.**
Spec §T9.2 step 5 (design/SPEC_w1t_mr_sitting_tui.md:444) says "Otherwise ST-PW-08, then step 4's screen again". Step 4 (:~436) is "cleared first". Read literally, the TUI draws ST-PW-08 and then clears it, so the holder who mistyped sees only the words again, with no "those are not words a and b". ST-PW-08's own text ("here are the words again") says it heads the words screen, but the spec never says so. Then the footers: ST-PF-25 (:1160) claims "that screen again after ST-PW-08", and ST-PF-26 (:1161) lists "ST-PW-08" as part of the check screen. On the screen that shows ST-PW-08 plus the words, ST-PF-26's "Filled in: words a and b … as if typed from the paper" is untrue (the holder typed wrong words), and the implementer must choose which footer applies. Only a changed practice run reaches it, so it is rare; it is still a screen-text gap and a footer that can be untrue.
Fix (a spec text edit, not a RED row; one reading only, so no DESIGN choice). Applied to a copy and the three replacements matched:
- :444 `Otherwise ST-PW-08, then step 4's screen again, then ST-PW-07 with the same a and b` -> `Otherwise step 4's screen again, cleared first, with ST-PW-08 as its first body line above ST-PW-06 (line mode: ST-PW-08 on stderr, then ST-PW-06 and the words), then ST-PW-07 with the same a and b`.
- ST-PF-26's cell `(its check screen, ST-PW-07, ST-PW-08 and ST-PW-09, steps 5-6;` -> `(its check screen, ST-PW-07, and ST-PW-09's screen, steps 5-6;`.
- ST-PF-25's cell `and that screen again after ST-PW-08)` -> `and that screen again with ST-PW-08 above ST-PW-06)`.
- Row `ms_w1t_plates_check` (:1319): after `ST-PW-08;` add `ST-PW-08 is the first body line of the second words screen, above ST-PW-06`.
(The gate could not be run on my copy: it printed `MISS setup: cannot read the base spec` outside a worktree. The edits touch no id or text cell the gate counts.)

## Minor
- M-1 §T19.8 (:~1870) "plate K's three containers … (100,000 and 600,000 iterations)": K has two containers, R the third; say "the three containers (K at 100,000, K at 600,000, R)".
- M-2 ST-PF-25's "the published one" and ST-PF-23's "published practice value" are true only for counts 6 and 12 (§T12.3 publishes those and their hashed-dice forms); a changed count of 7-11 gets a value derived by rule, not published. Say "the practice value".
- M-3 ST-START-12's "quit now (Ctrl-C) and choose another way to make it in mr-gui" shows in a practice sitting (line 908 makes practice mirror it), where there is no mr-gui step to take; ST-PF-21's footer there says nothing about it. Add a practice-only note or a footer.

## Nit
None.

## Fold accounting (all Claude Opus 5.5 medium)
Walk fold 6dc4b4167: 0. STOPs fold d23b0aef7: 0. T6/T7/BYO fold 52e5333ea: 1 (I-1 placement; M-3 from its BYO text). T8/digest fold 83873e602: ST-PF-26's ST-PW-08 claim (half of I-1), M-1, M-2. Earlier text: 0 new. Net by fold: walk 0, STOPs 0, T6/T7/BYO 2 (I-1, M-3), T8 2 (M-1, M-2; I-1's footer half).

0C / 1I / 3M / 0N
