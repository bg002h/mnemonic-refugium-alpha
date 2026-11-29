# FIX review r1 fold (transcription fold, Haiku high)

Commit: `a4daa40df38c082e4aa251b3062c4a4d717b4a80` on `fix/w14-stage2-fixed-shape`, local, not pushed. Only `design/FIX_w14_stage2_fixed_shape.md` changed (70 insertions, 31 deletions).

## Edits made (line numbers after the fold)

1. I-1 text, 8 occurrences. In place (single-line paragraphs): 97 (2.1.4), 232 (3.1), 243 (Rust, section 3), 574 (R3 expected), 577 (R3 note), 641 (rule C). Reflowed from the change to the paragraph end: 2.2.1 block lines 119-125 (reflow from 122, width 80 = longest unchanged line of that block), 4.4 block lines 449-455 (reflow from 451, width 88).
2. I-2 text, 7 occurrences. In place: 55 (2.1.1), 274 (3.4), 285 (Rust, section 3), 500 (R1 expected), 639 (rule A). Reflowed: 2.2.2 block lines 144-155 (reflow from 147, width 84 = longest unchanged line of that block), 4.1 block lines 373-383 (reflow from 376, width 88).
3. R1, I-1 RED case: paragraph at lines 521-531, verbatim from the report's lines 89-99, then the required sentence.
4. R1, I-2 RED assertions: paragraph at lines 533-538, verbatim from the report's lines 160-165, then the required sentence. Blank line 539, `### R2` at 540.
5. Build impact item 6 (line 687): appended the required clause before the final full stop.
6. Section 9 observation 1 (line 779): appended the required sentence.
7. Section 8 FOLLOWUPS: new entry `w14-stage2-fixed-shape-fix-r1-deferred-minors` at lines 748-762, inside the `~~~markdown` block after the `-deferred-minors` entry. The brief's entry gave no Tier, so I added `- **Tier:** \`v0.1-nice-to-have\`` (copied from the `-deferred-minors` entry) as its last field, which is that entry's field order. The brief's indentation was stripped by 3 spaces.

Reflow rule used: lines before the first changed line are untouched; from that line to the paragraph end the text is re-wrapped greedily at the stated width, keeping each line's prefix (`  ` or `> `).

## Check outputs

- `python3 -I /home/bcg/.claude/jobs/c00034d2/tmp/count.py design/FIX_w14_stage2_fixed_shape.md`:
  - `I1_old body 0`
  - `I1_new body 8`
  - `I2_old body 0`
  - `I2_new body 7`
  - `S9 0`
- `grep -cF` of each quoted title in `design/agent-reports/fix-w14-stage2-fixed-shape-r1.md`: 1, 1, 1, 1, 1, 1 (M-1 checked both with and without the trailing full stop).
- `git diff --stat`: one file changed.

## STOPs

None.

## Notes (not STOPs; the texts were applied as given)

- The I-1 and I-2 new texts put single backticks around `--shape` inside code spans already in the document (232, 274, 574, 577, 639, 641). Rendered markdown will close those spans early. Left as the reviewer wrote them.
