**⚠ architect w14s3-r3-I5: 1 answered; 0 prior rulings changed (1 Important found and fixed in the texts: edit 5)**

# Architect ruling: W-14 s3 plan r3, finding I-5 (mr#159)

Inputs read: `briefs/architect-standing.md`; `design/agent-reports/review-w14s3-plan-r3.md` I-5 (L92-106);
`design/SPEC_refugium_mr1.md` L23479-23487, L27990-28002, L30250-30262, the "Adding a person (addendum)"
page L23612-23640; `design/SPEC_w14_stage3_root.md` 1 (L19, L49-53), 1a (L66-91), 3.1 G14 (L139-141),
3.2 (L143-182), 4.2 (L295-340); `design/PLAN_w14s3.md` G3 (L82-86), G7 (L101-110);
`scripts/plan-w14s3-check.py` (L42-48, L302-345, L360-376); TRACE L6632; master `root.rs@e329ab29` L126.

## Q. May the AT20 paragraph's new-person advice be dropped?

**Answer: yes, drop the printed advice; the spec paragraph keeps one pointer sentence to the existing
"Adding a person (addendum)" page.** No printed text is added or kept.

Why. AT20 was a refusal text (exit 2) that carried the advice as its way out. Stage 3 S3 (stage-3 spec
L49) deletes AT20 whole and the refusal with it: 4.2 makes every letter B to P legal, so no run prints
it, and its premise ("this root makes only letters <list>, fixed in its words") is false after stage 3
(1, L24-27: the mask is a plan). Keeping the advice as printed text would need a new trigger and a new
text, which is a stage-3 scope change the architect's Q1 list (stage-3 spec L29-31) does not hold, and
1a (L84-85) defers "the adding-a-person-addendum page" rewrite to the own-root form. The advice itself
is not lost: the §5e page "Adding a person (addendum)" (SPEC_refugium_mr1 L23612-23630, unchanged by
stage 3) gives the same route (ordinary seed at a free letter, word 1 from that letter, dice or pills,
ms1 plate, `mr create --addendum-to`). A spec paragraph that only says "deleted" would leave a §5e
reader at the old J-B1 walk with no route, so it keeps one sentence pointing at that page (smallest
text that leaves no gap). Holder steps: unchanged (no printed text changes).

Corrections to the reviewer's texts. (a) The reviewer's text says only how a letter of another root
reads; 4.2's table also gives a letter on no seat (T17, AT27 on a later card) and a fingerprint-less
letter (exit 1, not matched). The text below states 4.2's rows and exit rule. (c) G14 prints on stdout
(stage-3 3.1 L139; master `root.rs` L126 is `r.line`, the report), while the Prints sentence's words are
on stderr; the text says "on stdout". (b) is the reviewer's text with the full printed phrase "not a
child of this root as read".

Found while running the texts (in scope, it makes G7's gate pass): edit (a) removes the spec text that
TRACE row `fj2_child_at20_text` (TRACE L6632) quotes, so `trace-quote-check.py` fails at G7 with
`NEW: TRACE L6632 fj2_child_at20_text: not in the spec: "this root makes only letters <list>, fixed in
its words"`. Plan G3 already deletes that test, but not its TRACE row: with the test deleted and the row
kept, `trace-runs-check.py` fails with `NEW: TRACE L6632 fj2_child_at20_text: test not found` and a
stale allowlist entry (`scripts/trace-runs-allowlist.txt` L112; rows list L178). Fix: the row and both
lines go in G3's commit (edit 5). The same gap may apply to `fi_root_t4m_empty_mask_refused` (deleted at
G1; TRACE L5658). Not run here, not in I-5's scope: the coordinator should check it.

Fold needed: yes (Haiku, verbatim). Prior rulings changed: none.

## Exact fix (match each old text once, whitespace normalised; write the new text as one line)

**Edit 1: `design/SPEC_refugium_mr1.md` §5e (L23479-23487).** Old: from
"**`mr child --letters` outside the mask** (owner, walk J-B1; **AT20**). Today's" to
"<list> the mask's letters, ascending, joined as a list." (the whole paragraph). New:
```
**`mr child --letters` outside the mask** (owner, walk J-B1; **AT20**): deleted by W-14 stage 3 (`design/SPEC_w14_stage3_root.md` S3, 4.2). `mr child` takes any letter B to P in `--letters`. With a card, a named letter is checked by 4.2's table: a letter on no seat reads T17 (AT27 on a later card), a letter whose every seat fails reads "letter <L> (seat @<i>): not a child of this root as read: no words printed", and the run exits 1 unless every named letter matched. A new person still gets an ordinary seed at a free letter, by the "Adding a person (addendum)" page below.
```

**Edit 2: `design/SPEC_refugium_mr1.md` §5e (L27997-27999).** Old:
```
(W-14 stage 1, errata E59 item 8: `mr child` refuses a letter its plate's mask does not list, AT20, so one command naming letters of two roots exits 2 with either plate)
```
New:
```
(W-14 stage 1, errata E59 item 8; since W-14 stage 3 a letter of another root reads "not a child of this root as read", so one command naming letters of two roots exits 1 with either plate)
```

**Edit 3: `design/SPEC_refugium_mr1.md` §7 `mr root` **Prints** (L30256-30257).** Old:
```
with "this root makes letters <list>",
```
New:
```
with G14's line on stdout ("this plate names letters <list>: …" or "this plate names no letter: …", `design/SPEC_w14_stage3_root.md` 3.1),
```

**Edit 4 (the G7 plan addition): `design/PLAN_w14s3.md` G7.** Anchor (old):
```
(18)-(22) close at B (page here, manual at M). Closes FOLLOWUPS `w14s3-spec-r3-i1`, `-i2`, `-items-20-21-both-forms`.
```
New (the anchor, then these lines):
```
(18)-(22) close at B (page here, manual at M). Closes FOLLOWUPS `w14s3-spec-r3-i1`, `-i2`, `-items-20-21-both-forms`.
   Three `design/SPEC_refugium_mr1.md` places outside section 5's list also change (FOLLOWUP
   `w14s3-r3-I5`, closed here; ruling `design/agent-reports/architect-w14s3-r3-I5.md`). Match
   each old text once with whitespace normalised (as `plan-w14s3-check.py` `norm` does) and
   replace it with the new text as one line; each text below runs to the end of its line:
   - (a) §5e. Old: from "**`mr child --letters` outside the mask** (owner, walk J-B1; **AT20**). Today's" to "<list> the mask's letters, ascending, joined as a list." New:
     **`mr child --letters` outside the mask** (owner, walk J-B1; **AT20**): deleted by W-14 stage 3 (`design/SPEC_w14_stage3_root.md` S3, 4.2). `mr child` takes any letter B to P in `--letters`. With a card, a named letter is checked by 4.2's table: a letter on no seat reads T17 (AT27 on a later card), a letter whose every seat fails reads "letter <L> (seat @<i>): not a child of this root as read: no words printed", and the run exits 1 unless every named letter matched. A new person still gets an ordinary seed at a free letter, by the "Adding a person (addendum)" page below.
   - (b) §5e. Old:
     (W-14 stage 1, errata E59 item 8: `mr child` refuses a letter its plate's mask does not list, AT20, so one command naming letters of two roots exits 2 with either plate)
     New:
     (W-14 stage 1, errata E59 item 8; since W-14 stage 3 a letter of another root reads "not a child of this root as read", so one command naming letters of two roots exits 1 with either plate)
   - (c) §7 `mr root` **Prints**. Old:
     with "this root makes letters <list>",
     New:
     with G14's line on stdout ("this plate names letters <list>: …" or "this plate names no letter: …", `design/SPEC_w14_stage3_root.md` 3.1),
```

**Edit 5: `design/PLAN_w14s3.md` G3.** Old:
```
`chain_text::at20` deleted (and `fj2_child_at20_text`),
```
New:
```
`chain_text::at20` deleted (and `fj2_child_at20_text`, with its TRACE row, the §5e row quoting "this root makes only letters <list>, fixed in its words", and its lines in `scripts/trace-runs-rows.txt` and `scripts/trace-runs-allowlist.txt`),
```

**Edit 6: `design/PLAN_w14s3-coverage.tsv`**, after its last line (`FU<TAB>w14s3-spec-r3-items-20-21-both-forms<TAB>FOLLOWUPS<TAB>applied:G7`) add the tab-separated line `FU<TAB>w14s3-r3-I5<TAB>FOLLOWUPS<TAB>applied:G7`.

**Edit 7: `scripts/plan-w14s3-check.py` L45 `OWED`.** Old `"w14s3-spec-r3-items-20-21-both-forms"}` -> new `"w14s3-spec-r3-items-20-21-both-forms", "w14s3-r3-I5"}`. Without it, `followups P0` fails ("w14s3-r3-I5: status owed-to-build after P0, want deferred-minor", seen).

**FOLLOWUPS entry** (append to `design/FOLLOWUPS.md`; slug as the brief gives it):
```
### `w14s3-r3-I5`

- **Status:** `owed-to-build`
- **Owning phase:** W-14 stage 3 build
- **Source:** `design/agent-reports/review-w14s3-plan-r3.md`, finding I-5; ruling `design/agent-reports/architect-w14s3-r3-I5.md`
- **Owed:** at plan step G7, `design/SPEC_refugium_mr1.md` §5e's AT20 paragraph, §5e's "W-14 stage 1, errata E59 item 8" parenthesis and §7 `mr root` **Prints**' "this root makes letters <list>" become the plan G7 (a)-(c) texts.
- **RED row:** `python3 scripts/plan-w14s3-check.py oldtexts` lists `design/SPEC_refugium_mr1.md: mask does not list` and `this root makes letters` on the plan's base (exit 1); GREEN at G7 when it lists nothing but `S_HINT_LIT` (deleted at G8).
```

## Run (scratch copies of the live worktree; the worktree was not edited)

Applier: a whitespace-normalised regex replace that asserts exactly one match per old text, on copies
of design/, scripts/, crates/*/src and fj3_common under the session scratchpad.
- All 7 edits: "matched once" each (3 spec, 2 PLAN, coverage tsv, check script).
- `oldtexts` after edits 1-3: SPEC_refugium_mr1 "this root makes letters" 4 -> 3, "mask does not list"
  5 -> 2. The rest (L14939, L20065, L20486, L20491, and the §7 `mr child` lines at e329ab29 L30302-30306)
  are section 5's listed lines or §5c pages G7 already rewrites.
- `rows`, `steps` ("all 13 defined"), `coverage` ("220 lines ... all resolve"), `edits pre` ("2 rows ok"):
  exit 0. `followups P0`: ok; `followups G6`: no I5 line; `followups G7` with the entry still owed:
  "w14s3-r3-I5: status owed-to-build after G7, want closed"; with it closed: no I5 line.
  `test_plan_w14s3_check.py`: "self-test: all plants caught".
- TRACE: edits 1-3 alone make `trace-quote-check.py` exit 1 (the L6632 NEW line above); deleting
  `fj2_child_at20_text` (test only) makes `trace-runs-check.py` exit 1 (test not found + stale
  allowlist entry); with edit 5's row and lines also removed, both exit 0 (quote: "0 new, 189
  allowlisted; 0 stale"; runs: "0 new ... 0 stale allowlist entries").
- Note: during this run another session changed the live worktree (a `parse_log` change to
  plan-w14s3-check.py and its test, then committed; `fold-w14s3-plan-r3.md` untracked). Edits 4-7's
  anchors were re-matched against the live files after that change.

Not covered: the build itself; whether `fi_root_t4m_empty_mask_refused`'s TRACE row has the same gap;
the toolkit manual (G7 does not touch it).

## Essential files

- design/SPEC_w14_stage3_root.md:15-91, 139-182, 295-340
- design/SPEC_refugium_mr1.md:23479-23487, 23612-23630, 27990-28002, 30250-30262
- design/PLAN_w14s3.md:82-86, 101-110
- scripts/plan-w14s3-check.py:42-48, 302-345, 360-376
- design/TRACE_mr_v0_1.md:6632
- scripts/trace-runs-rows.txt:178; scripts/trace-runs-allowlist.txt:112

C / I / M / N: 0 / 1 / 0 / 0 (the I is the TRACE-row gap that edit 5 fixes; I-5's own ruling is above)
