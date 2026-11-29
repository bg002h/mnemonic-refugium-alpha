architect claude-opus-5-5: 4 answered; 0 prior rulings changed
Model: Claude Opus 5.5 (claude-opus-5-5). Mode: architect (standing brief `coordinator/briefs/architect-standing.md`), 2026-11-18.
Question file: `coordinator/briefs/architect-w1-build-stop-b1.md`. Inputs: mr `build/w1-sitting` 7b3971e32 (STOP report
`design/agent-reports/build-w1-sitting-stop-1.md`). Patch: `/scratch/cache/arch-w1-stop-b1.patch` (spec, plan, coverage TSV).
No ruling of Brian's changes. One plan cell is corrected, not a ruling: `ms_plan_root_numbering`'s mutant "numbering
checked after the key blocks" contradicts §4.3's "after the grammar" (spec L264); it now reads "ST-PLAN-14 checked before ST-PLAN-26".

## Q1. The line each ST-PLAN text names
Answer: the patch adds this to spec §4.3, after item 6 (exact text, erratum E-SIT-1):
```
Lines (E-SIT-1): the `line` each ST-PLAN text names.
- ST-PLAN-10: the `seat` or `hot-seat` line. ST-PLAN-17, ST-PLAN-18: the key's `make` line.
- ST-PLAN-23: the first `hot-path` line that is not, in its place, the line §4.2 gives (the first to fourth; a fifth without `hot-seat`; a sixth); with one to three `hot-path` lines, the `hot` block's first line.
- ST-PLAN-24: the fifth `hot-path` line, when it is not `hot-seat`'s path; with `hot-seat` and four `hot-path` lines, the `hot` block's first line.
- ST-PLAN-26: the first `root <n>` line whose `<n>` is not its block's place. ST-PLAN-11: the root's `letters` line. ST-PLAN-13: the root's `root <n>` line.
- ST-PLAN-12, ST-PLAN-14, ST-PLAN-27: the key's `make grown root <n>` line.
- ST-PLAN-15, ST-PLAN-19: the later key block's first line. ST-PLAN-16: the later `seat` or `hot-seat` line.
- ST-PLAN-21: the `hot <L>` line. ST-PLAN-22: the `hot-parent` line. ST-PLAN-20: the `hot-holder` line.
```
Why: one rule, three cases: the line whose value is refused; the later of two for a repeat (as ST-FILE-05); the block's
first line for something missing (ST-FILE-06, spec L219). This is the builder's table except ST-PLAN-13 (root line, not
`letters` line): phase 0's twin of that check, ST-RR-05 form c, names "the `root` line" (spec L784), and a `letters none`
root that grows no key is a missing thing. The builder's ST-PLAN-23 rows are made exact (which line for a short or long list),
and ST-PLAN-24 gains the missing-fifth case. Plan: legs 19-26 of §4 give every ST-PLAN row's input, line and whole reason
(numbers below). Spec §18.2 cells stay as they are (the line rule is in §4.3; the legs pin the numbers). Fold: yes (patch).

## Q2. Check order; a wrong-coin `hot-path`
Answer: spec §4.3 gains (exact text, erratum E-SIT-2):
```
Order (E-SIT-2). §4.2's ST-PLAN-10, -17, -18, -23 and -24 are value rules: each is raised where that line's ST-FILE-09 would be (block by block in file order; in a block, after its ST-FILE-04, -05, -06 and -10, then line by line), and a hot block's missing `hot-path` line after its other lines. The checks of this section run once the whole file has passed §4.1 and §4.2: items 1, 2, 3 and 5 in that order, within an item the ids in the order it names them (item 2: ST-PLAN-12, -11, -13, -27), each id's first line in file order. The first refusal found is the one reported. A seat or hot-seat path of the form `m/270028h/<c>h/<k>h` whose `<c>` is not the network's is ST-PLAN-10, any other bad path ST-FILE-09; a `hot-path` line is ST-PLAN-23 or ST-PLAN-24 whatever is wrong with it, its coin included (`<c>` in ST-PLAN-23's text is the network's).
```
A `hot-path` with the wrong coin (`m/86h/0h/0h` on signet) is **ST-PLAN-23**, not ST-PLAN-10 (builder's (b) replaced).
Why: §4.2 states those five ids under "Values" (spec L254-261), and §4.3's heading says its checks run "after the grammar"
(L264): so the §4.2 ids are grammar, raised like ST-FILE-09. The shipped I2 reader does exactly this per block: structure first
(`text::walk_block`, `crates/mr-codec/src/sitting/text.rs:158-183`), then each line's value in file order
(`handback.rs:427-480` `parse_hot`), so the I1 parser reuses it unchanged; the builder's "all ST-FILE first, then the five"
would make the parser defer a value error found mid-read (a second pass for no holder gain). §4.2 ties `<c>` to ST-PLAN-10
in the `seat`/`hot-seat` sentence only (L256-257); the `hot-path` sentence is the whole line's form, ST-PLAN-23 (L257-258),
whose text already prints the right coin (`(each /1h/0h)`). The plan's mutant "applied to the hot-path lines only" is a reader
that checks hot-paths and skips seats; it stays killable. Item order (not phase 0's "file order of the line named", L778) is
what the plan's mutants for `ms_plan_mask_rules` already name and lets each check stop at its first hit; a tie on holder value
(mr-gui writes the plan; these are bug paths), so the smaller text. Plan: mutant cells of `ms_plan_coin_mismatch`,
`ms_plan_mask_rules`, `ms_plan_root_numbering` updated; legs 19 (grammar first), 20 (item 2 order), 21 (item 3 order),
25 (hot-path counts), 26 (ST-PLAN-26 before -14) pin the order. Fold: yes (patch).

## Q3. `payload::write` and a bad title
Answer: builder's (a), widened to the reader. Signature `payload::write(&Payload) -> Result<Vec<u8>, FileError>` (the
other writers stay `-> Vec<u8>`). Spec §2.2 gains: "I3's `payload::write` alone is `write(&Payload) -> Result<Vec<u8>,
FileError>` (§6, E-SIT-3)". Spec §6 `title` bullet gains (exact):
```
`payload::parse` and `payload::write` refuse any other title (more than 18 `char`s, or one `char::is_lowercase`) with ST-FILE-09 at the `title` line, `<rule>` `title is at most 18 characters, with no lower-case letter`; `write`'s `Err` names the line of the file it would have written (line 5). `sit` makes every title by this rule and calls `write(…).expect(…)`: a refusal there is a bug and panics (§3.5's panic wipe) (E-SIT-3).
```
Why: row `ms_payload_titles_fit` (spec L1433) says a 19-byte title is "refused by `payload::write`", which §2.2's `Vec<u8>`
cannot do; an `Err` is a value a test asserts (a panic is not), and one rule in both `parse` and `write` means `sit` cannot
write a payload W6's reader refuses. `sit` cannot reach the `Err` (it forms titles from §6's three patterns), so it needs no
exit code or text: `expect` routes a bug to the existing panic wipe. Rejected: (b) a panic in `write` (untestable as a
value, leaves `parse` unruled); a `Title` newtype (a new public type and K row for the same check). Plan: S1 names the
signature; mutant cell of `ms_payload_titles_fit` gains "a refusal that panics instead of returning `Err` at line 5"; leg 27.
Fold: yes (patch).

## Q4. `w1-plan-r1-m12` (fixture plan-ids)
Answer: confirmed as the builder read it: `plan-k` 0000001a, `plan-kb` 0000001b, `plan-root` 0000002a, `plan-root-e`
0000002b, `plan-hotq` 0000003a, `plan-none2` 0000004a, each with `plan-c.txt`'s header (signet). Written into §18.1 (E-SIT-4)
so the fixtures are spec'd, not chosen at S1. Why: all match `[0-9a-f]{8}`, all distinct from `0000000c`, `3f9a0c1e` and J1's
`00000001`; no §18.2 row prints these ids (grep of L1409-1557 for 8-hex values: only `00000000`). The FOLLOWUPS line
`w1-plan-r1-m12` is closed by S1's RED commit (the fixtures). Fold: yes (patch).

## What a correct reader prints (run)
No codec exists at 7b3971e32 (S1 not built), so I wrote a scratch reference reader of §4 under these rulings
(`planref.py`, scratchpad) and ran it on the §18.1 fixtures (built from §4.4 and §18.1 text, plan-ids as Q4) and each leg's
input. All seven fixtures parse (`OK`). Output (`mr-sitting: plan <path> line <n>: ` prefix dropped below):
```
coin_mismatch plan-c 0h: line 9: path m/270028h/0h/1h has coin 0h, but network signet uses 1h
hot-path m/86h/0h/0h on signet: line 40: the hot-path lines are m/86h, m/84h, m/49h, m/44h (each /1h/0h), in that order, then the hot seat's path if hot-seat is given
plan-root letters B,D,F + key D seat 0h: line 20: path m/270028h/0h/2h has coin 0h, but network signet uses 1h
letters B,D,F: line 6: root 1 lists letter F, but no key grows from root 1 at F
letters B: line 19: key D grows from root 1, whose letters do not list D
plan-none2 key D grown root 1: line 10: root 2 (letters none) grows no key
plan-root key D grown root 2: line 19: key D grows from root 2, which this plan does not have
letters B,F (12 vs 11): line 19: key D grows from root 1, whose letters do not list D
plan-c + key C carol heir @2: line 11: letter C is given to two keys
plan-c + key D carol heir @1: line 15: seat @1 is given twice
plan-c + key D bob cosigner @2: line 11: bob has two keys for role cosigner: one key per person and role
plan-c + key C carol heir @1 (15 vs 16): line 11: letter C is given to two keys
plan-k make draws / key K: line 8: make existing needs key ?, and key ? needs make existing
plan-c make grown seed B: line 8: make grown seed is not built yet (W-14 stage 5a)
hot-holder carol: line 36: the phone wallet's parent is alice's seed, not carol's: a phone wallet grows only from its holder's own seed
hot E 12: line 35: the phone wallet's parent, seed E, is not a key of this plan
plan-hotq hot-parent erin heir: line 13: hot-parent erin heir names no brought key of this plan
hot-paths 84 before 86: line 40: (ST-PLAN-23 text as above)
hot-seat @5 + fifth m/270028h/1h/6h: line 45: the last hot-path must be hot-seat's path m/270028h/1h/5h
hot-seat @5 + four hot-paths: line 35: the last hot-path must be hot-seat's path m/270028h/1h/5h
hot-seat @5 + fifth m/270028h/1h/5h: OK
three hot-paths: line 35 / fifth m/44h/1h/0h without hot-seat: line 44: (ST-PLAN-23)
hot-floor 15: line 37: hot-floor 15: hot-floor is none or 0 to 14
plan-none2 root 2 -> root 3: line 10: root numbers run 1, 2, 3 and so on, in order
plan-none2 key B -> key A: line 18: key A cannot grow from a root: a root's children are B to P
titles: 33 titles, max len 17, all ok; 'KEEP; DO NOT LOAD!!' (19) and 'Seed C': Err line 5: title <T>: title is at most 18 characters, with no lower-case letter
```
These are legs 19-27's expected values verbatim. Not run: a Rust RED/GREEN (no skeleton exists before S1). What the build
must show: each leg 19-27 RED at S1 (`plan::parse` / `payload::write` panic `not implemented`), GREEN at S2 with exactly the
lines and reasons above. Note the plan-full renames of the spec rows' inputs ("two `key C`" by renaming key D) hit ST-PLAN-12
first under item order; leg 21's inputs (plan-c plus one block) are the single-fault files to use.

## Patch and gate
`/scratch/cache/arch-w1-stop-b1.patch` (sha256 d5c49a6f…6899; 3 files, +65 -8): spec §2.2, §4.3 (Order, Lines), §6, §18.1,
§20 (E-SIT-1 … E-SIT-4, written as §20's other entries: bold name, change, "Justification:"); plan S1, four mutant cells,
legs 19-27; coverage TSV +8 rows (one per new spec sentence). `git apply --check` against 7b3971e32 in the build worktree:
clean (no output, exit 0). Plan gate, plan mode, in a git clone of 7b3971e32 carrying the patch (own CARGO_TARGET_DIR):
`RESULT: PASS (0 misses; 867 coverage rows; 112 spec rows; 141 plan rows; 17 filters; mode plan)` and last line `GATE PASS`
(log `/scratch/cache/arch-b1-gate2.log`, clone `/scratch/cache/arch-b1-gate2`; 867 = 859 + the 8 new TSV rows). The spec gate
(check 1 of the plan gate) passed inside it.

## FYI Brian (holder-visible wording I ruled)
- The `<n>` printed in every ST-PLAN refusal (Q1's list), and which of ST-PLAN-10/-23 a wrong-coin `hot-path` prints (-23).
- ST-FILE-09's rule for an I3 title: `title is at most 18 characters, with no lower-case letter` (seen only through W6's
  reader; `sit` cannot reach it).

## Recorded, not gating
- Secret handling (non-gating by the 2026-08-27 ruling; for FOLLOWUPS): §4.1's ST-FILE-09 form `<key> <value>: <rule>`
  applied to I3's `ms1` line would print the secret string in the refusal (W6 reading a bad payload). Repro once
  `payload::parse` exists: a payload whose `ms1` value fails its rule; the `FileError` reason holds it. Suggest the `ms1`
  refusal print `ms1 <hidden>`.
- Not ruled (no question asks; the reader decides, both fail closed): `key ?` with `make grown seed B` meets ST-PLAN-17 and
  -18 on one line (the scratch reader reports -18).

Essential files
- /scratch/cache/arch-w1-stop-b1.patch (all of it, 153 lines)
- design/SPEC_mr_sitting.md:209-277 (§4.1-§4.3, with the patch's §4.3 additions after item 6)
- design/SPEC_mr_sitting.md:385-407 (§6 I3), 1069-1095 (ST-FILE, ST-PLAN texts), 1377-1390 (§18.1), 1413-1433 (§18.2 plan/payload rows)
- design/PLAN_w1_sitting.md:63-76 (S1, S2), 205-223 (codec rows), 435-468 plus legs 19-27 (§4)
- crates/mr-codec/src/sitting/text.rs:152-183 (`walk_block`), crates/mr-codec/src/sitting/handback.rs:427-480, 497-556

Counts: 4 questions answered; 0 prior rulings changed; 4 errata (E-SIT-1..4); 9 plan legs added; 0 Critical, 0 Important.
