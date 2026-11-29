r3: 0C/0I/0M/0N

# FIX fold r2 scoped review (r3): `495e42db` vs `7d1b4918`

Reviewer: Sonnet xhigh, scoped to `git diff 7d1b4918 495e42db -- design/FIX_w14_stage2_fixed_shape.md`. Signet, published seeds only. No file changed except this report; no scratch worktree created.

**The one question: yes.** Fold r2 applied the r2 I-1 exact fix faithfully, and every command of steps 1 and 2 of the "Fold r1 (FIX review r1 I-1)" paragraph runs as printed with the stated outcome.

## Check 1: faithful transcription

- Machine check (python, whitespace-normalised): applying the r2 report's two I-1 replacements to the `7d1b4918` doc (each old string occurs once) and removing the new FOLLOWUPS entry gives text equal to the `495e42db` doc. So the fold changed no other word. The edits are:
  - item 1: `member … --epoch 0 --slot 0 --as descriptor` becomes `member … --epoch 0 --slot 0 --as descriptor --seat-check SEATCHECK_1`;
  - item 2: " (the `member` command keeps its `--seat-check SEATCHECK_1`)" is inserted after "The same two commands with `--shape 1`".
- The only layout change is a re-wrap of item 1's and item 2's continuation lines, which keep the 3-space list indent (doc lines 524-528).
- FOLLOWUPS entry `w14-stage2-fixed-shape-fix-r2-deferred-minors`: its six quoted item strings (M-1, N-1, N-2, N-3, "Clause 3 reading.", "Dropped shapes.") each occur exactly once in the r2 report. The section names "Findings" and "Ungraded design concerns" exist as `##` headings in it. The "Surfaced" counts (0 C / 1 I / 1 M / 3 N) and the persist commit `7d1b4918` match. The RULES quote ("Minors and Nits go to FOLLOWUPS") is the same one the r1 sibling entry uses; it is not from the report.
- `git diff --check` clean. `~~~` fence lines: 110 (even), and the entry sits inside the existing `~~~markdown` block.

## Check 2: RED rows run as printed

Binary: installed `mr 0.1.0-dev (5b9a17bb)` (production equal to base `11b851a6`). Kit: `/scratch/code/shibboleth/review-fixshape-r2-tools/kits` (TWO card, P1T, SCT). Fill for `…`: the card, `--network signet --height 1265000 --time 1930000000 --accept-tip --seeds Q_A --keys PLATE_1`; Q_A passed as one quoted value.

| step | command (as printed, `…` filled) | exit | asserted lines |
|---|---|---|---|
| 1 | `address … --epoch 0 --slot 0 --index 0 --seat-check SEATCHECK_1` | 1 | stdout 178 bytes, 0 `address (`, 0 `receive: `; stderr's last line is R3's old line (`For FIXED funds, keep the intended epoch and policy; `--accept-deadline`, if intentionally chosen, retries that same member, and other guardrails still apply (§7a).`) |
| 1 | `member … --epoch 0 --slot 0 --as descriptor --seat-check SEATCHECK_1` | 1 | stdout 0 bytes; stderr has the same R3 old line |
| 2 | `address … --epoch 0 --slot 0 --index 0 --seat-check SEATCHECK_1 --shape 1` (no `--accept-deadline`) | 0 | `address (receive, index 0, shape 1 (id b24ac52a)): tb1qzp3htpmp8feyyd898rtn2d8erhjjg9vq9f3p5mqkxhn4ulwr4umsgp2h39` |
| 2 | `member … --epoch 0 --slot 0 --as descriptor --seat-check SEATCHECK_1 --shape 1` (no `--accept-deadline`) | 0 | 4 `after(1280000)`, 0 other `after(`; `member (0, 0): chain 2, keys at /2/* (receive) and /3/* (change); shape 1 (id b24ac52a)` |

Step 1 on the base binary therefore fails now (R3's old line present) and step 2 passes with the stated output, as the paragraph's last sentence says. The new-line half of step 1 (stderr holds R3's new line) needs the production edit and was not re-run here; the r2 review executed it on `mr-new`, and fold r2 changes neither fix's text.

## Findings

None.

## Ungraded design concerns

None new. The `member` command at doc line 792 (section 8, no `--keys`, so no seat check needed) is a different command and already in scope of section 8.
