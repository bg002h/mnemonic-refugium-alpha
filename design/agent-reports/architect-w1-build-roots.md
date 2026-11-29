architect claude-opus-5-5: 4 answered; 0 prior rulings changed

# Architect (Claude Opus 5.5, claude-opus-5-5): W1 build resume 5, roots (S16/S17)

Head 309ed75a4 (mr build/w1-sitting). Patch /scratch/cache/arch-w1-roots.patch (spec, plan, TSV only; E-SIT-30..33).
Sources read: build report "Resume 5" L155-199; spec §3.7, §8.1-§8.4, §9, §10, §11, §15 line-mode rule, §18.1;
plan L395-400, L301, L745; `crates/mr-cli/src/root.rs@4e927cc7` L52-110; `crates/mr-codec/src/app/root.rs@4e927cc7` L19-38, L80-92.

## 1. (a) `ms_sit_transcript_root`: order and prefixes. RULED (E-SIT-30); plan row rewritten
The plan's order is a defect: §8.1 step 6 and §11.1 make the plates run roots first, then keys in plan order, and
§11.2 step 3 puts ST-PL-15 (root) and ST-PL-16 (each grown key §10 asks) on the ROOT's check screen, so both come
before key B's ST-PL-13 screen. ST-PL-15/16 already begin with `<ST-NAME>: ` / `<ST-NAME-04>: ` in §15's table
(spec L1210-1211, patched numbering); they are lines of the check screen (§15 starts that screen with ST-PL-03), so they get no second prefix.
Names: ST-PL-15 for the root = `Root 1 (alice, creator): its passphrase, …`; ST-PL-16 for B = `Seed B (alice, creator),
grown from root 1: its own passphrase, …`. The builder's S16 input scripts (root plate then ST-PL-15, ST-PL-16, then B's
Enter, then plate SEED D) match this order.
Exact list (plan L395 new bullet; whole lines, in order, others may come between): ST-NAME-01+ST-M-01; Q35's whole line;
ST-NAME-01+ST-PP-01; ST-PP-03; K11; K12 line (root-1 entropy, `r`); ST-NAME-04(B)+ST-PP-05; ST-PP-01; ST-PP-03;
ST-PP-06 (seed B); `Root 1 (alice, creator)`; ST-PL-01/02 (KEEP; DO NOT LOAD); ST-NAME-01+ST-PL-03; ST-PL-15 (root);
ST-PL-16 (B); ST-PL-04; `Seed B (...)` alone; ST-PL-13; ST-UI-01; `Seed D (...)` alone; ST-PL-01/02 (SEED D);
ST-NAME-04(D)+ST-PL-03; ST-PL-04. Negatives: no ST-PP-05/ST-PP-01 for D; no doubled ST-NAME. Stdin = the S16
`root_session("r", "x")` script. Filter count: plan L745 already reads `FILTER mr-sitting 9 0 test(/^sit_roots::ms_/)`
at 309ed75a4: nothing to change; the 9th row lands with this test. Fold: yes (builder writes the row, RED with S16's).

## 2. (b) The root's draws prompts and what follows the coin block. RULED (E-SIT-31; §8.3 L513-518 added)
The builder's assumption is right and was already decided: §3.7 L206 "Multi-line inputs (draws, words, typed plates) read
lines until the first empty line", and `mr root`'s own prompts say "then an empty line to end" (root.rs@4e927cc7 L68-76,
read with `ask_until_empty`). Open were the whole prompt lines (§8.3 quoted them with `…`) and the extra `mr root` lines.
Ruled: one screen, `ST-NAME-01: ` + ST-M-01, then unnamed the method's whole prompt: `3` `type your 237 coin flips (H or
T), on as many lines as you like, then an empty line to end:` (Q35's line), `2` Q36's line, `4` TOSS_RULE then Q37's line,
`1` ST-D-01 with N 237, about 142 rolls (237 / (10/6) = 142.2), line-mode suffix. Not printed: HISTORY_OFF_LINE (ST-START-05
already printed it, §3.3) and NONE_WARNING (`mr root` prints it for a typed `--letters none`; in `sit` mr-gui chose the
letters). A refusal: its §9.1-§9.5 text (K3's error text, no `mr: `), then the prompt again, unnamed (§15 L1293). Then the
passphrase screen: `ST-NAME-01: ` + ST-PP-01, ST-PP-03 (§10 L624: ST-PP-01 for every made seed), K11 for a non-empty one
(app/root.rs L33-35 prints it right after the repeat), then the K12 line, always (`mr root` L98-101 prints it for an empty
passphrase too; §10 "shown once after its passphrase"). A grown key §10 asks no passphrase (key D) prints nothing at §8.1
step 4 (§8.4's "Screen ST-NAME-04" names its screens; §15's closed list has no derive screen). Fold: S17 GREEN.

## 3. Reading 35 (brought key, ST-PL-12 not yet asked, counts as "another plate", ST-PL-06). CONFIRMED (E-SIT-32)
Why: at that moment its plate can still be made (`y`), so the typed seed is one of this session's; ST-PL-07 ("a
character is mistyped or mis-engraved ... engrave it again") would send the holder to redo a correct plate. After `n` it
is checked from its own backup and is no plate (E-SIT-24 stands). §11.2 step 4 L661-664 now says so. Fold: none (built).

## 4. Scan of S17's sections (§8.3, §8.4, §10, §11.2 steps 3-5): one more open point. RULED (E-SIT-33, §3.7 L197-198)
In the TUI every screen replaces the last (§3.7 L200 "A screen shows: line 1, the name ..."), so a text printed after a
screen's last answer is never seen: the root's K11 warning and K12 line (§10 says the fingerprint is shown), ST-PP-06,
ST-BR-06, ST-BR-10. Ruled: in the TUI such a screen ends with ST-UI-01; line mode is unchanged (stderr keeps the text), so
no line-mode script or S16 row changes. Owner S25 (TUI); no S17 change. Rest of the scan: ST-PL-08's order for a root plate was
also open (section 6, E-SIT-34); ST-PL-03's `24` for a root is decided (§11.2 step 3). Nothing else open.

## 5. Run what I ruled
- `ms_sit_transcript_root` written in a scratch clone (/scratch/cache/arch-w1-roots-edit, `crates/mr-sitting/tests/sit_roots.rs`,
  appended; not in the patch: the builder writes the row). RED on 309ed75a4: see below. GREEN needs S17 (no fix exists yet).
  RED output (`/scratch/cache/arch-roots-red.txt`, `cargo nextest run --locked -p mr-sitting -E 'test(/^sit_roots::ms_sit_transcript_root$/)'`):
  `FAIL [0.027s] (1/1) mr-sitting::sitting_tests sit_roots::ms_sit_transcript_root` ... `Run { code: 101, ... mr: internal error (a bug)
  at crates/mr-sitting/src/session.rs:183` (the `unimplemented!("roots (S17)")`), `1 test run: 0 passed, 1 failed`. It compiles, and every
  text in it is built from §15/K constants (`T22_ROOT_FORM`, `t22_seed_form`, `screen_fingerprint_line`). The test is in
  `/scratch/cache/arch-roots-test.patch` (against 309ed75a4) for the builder to take as is.
- E-SIT-32 needs no new row (built as the builder's reading 35, resume 5). E-SIT-34 and E-SIT-33 are owned by S17 and S25 ("covered by S17/S25" TSV rows,
  as E-SIT-24's): a leg "root passphrase `r` at ST-PL-15 for a root made with none: ST-PL-08 names `Root 1 (alice, creator)`" is
  the builder's to add to `ms_sit_plate_wrong_passphrase` at S17 GREEN if wanted; not required by this patch.

## 6. E-SIT-34 (§11.2 step 4, L669-671): the root comes first in a root plate's compare. RULED
§11.2 said "ST-PL-08 naming the first key whose keys differ" with no order, and the root's own fingerprint was not named.
A mistyped root passphrase changes every regrown child, so naming the first grown key would send the holder to retype B's
passphrase while the root's is wrong (C-class: a wrong instruction). Ruled: root first (its master fingerprint with
ST-PL-15's passphrase; a difference names ST-NAME-01), then its grown keys in plan order. S16's `ms_sit_plate_wrong_passphrase`
(root passphrase right, B's wrong: names Seed B) agrees.

## Gates (all on a `git clone` of 309ed75a4)
- `git apply --check /scratch/cache/arch-w1-roots.patch` in /scratch/cache/wt-mr-w1-build (309ed75a4): OK (no write).
- `bash scripts/spec-gate-mr-sitting.sh` on the patched copy: `RESULT: PASS (0 misses)` (`/scratch/cache/arch-roots-specgate-new.txt`).
- `bash scripts/plan-w1-sitting-gate.sh` (plan mode): 309ed75a4 `FAIL (14 misses; 893 coverage rows ...)`, patched `FAIL (14 misses;
  899 coverage rows ...)`; `diff` of the MISS lines: none (`no-new-miss`). The 14 are the build's progress (filters now-count 0,
  resolved OWNED ids), unchanged. Logs `/scratch/cache/arch-roots-plangate-{base,new}.txt`.
- The patch: spec §3.7, §8.3, §11.2 step 4 (two places), §15 line-mode rule, errata E-SIT-30..34; plan L301 mutants cell, L395
  new `ms_sit_transcript_root` bullet (the old shared bullet keeps drawn/brought/hot); TSV +6 rows.

## FYI Brian (holder-visible wording ruled)
- A root's draws screen prints `mr root`'s whole prompt (`type your 237 coin flips (H or T), on as many lines as you like, then an
  empty line to end:` etc.); no history-off line and no `--letters none` warning inside `sit`.
- TUI only: one extra `press Enter to go on` after a screen whose last text follows its answer (the root's passphrase warning and
  fingerprint line, ST-PP-06, ST-BR-06, ST-BR-10). Line mode unchanged.
- A wrong root passphrase at a root plate's check says `... with the passphrase typed for Root 1 (alice, creator) the keys differ`.
- Not changed, flagged only: ST-PP-01 tells the root holder the root passphrase is needed "to sign", and ST-PL-15 says "as <person>
  types it to sign"; a root never signs (its grown seeds do). Both texts are decided spec text; a wording change is Brian's
  (WORDING_REVIEW row), not this fold's.

## Essential files
- design/SPEC_mr_sitting.md (patched): L195-199 (§3.7 E-SIT-33), L501-519 (§8.3 E-SIT-31), L655-673 (§11.2 steps 3-4,
  E-SIT-32, E-SIT-34), L1284-1295 (§15 line mode, E-SIT-30), L1744-1748 (E-SIT-30..34)
- design/PLAN_w1_sitting.md (patched): L301, L395-407
- /scratch/cache/arch-roots-test.patch (the row's test, `crates/mr-sitting/tests/sit_roots.rs` appended)
- crates/mr-sitting/tests/sit_roots.rs L40-72 (`start`, `root_session`: the row's stdin)

Counts: 4 questions answered (a, b, reading 35 CONFIRMED, scan: 2 more points ruled E-SIT-33, E-SIT-34); 5 errata; 0 prior rulings
changed; 1 RED row run (fails as stated); Critical 0, Important 0 (E-SIT-34 closes a would-be wrong instruction before it is built).
