**⚠** r2: 0C/1I/9M/0N

# Review r2: W1 phase-0 build plan (fold f5979f780)

Reviewer: Claude Sonnet 5.5 (claude-sonnet-5-5), agent type reviewer, medium effort, 2026-11-16. Read-only in
`/scratch/cache/wt-mr-refugium-os` (head f61cde64b). Scratch: `/scratch/cache/r2rev` (own CARGO_TARGET_DIR).

## 1. Resolution table (r1 I-1..I-11)

| r1 | Fold hunk | Verdict |
|---|---|---|
| I-1 | plan :210 (ii) "exit 0 (the shipped default-walk rule ...); stdout holds D's K70 line ..., then ST-C-04 for D and seat @1 as the next line; no ST-C-04 for B; `letter B: matched`" | RESOLVED. Checked against `child.rs:276-290,356-360` (K70 text equal, `bad` unset, `!matched_any` false) and §14.9 items 2(b), 4, 5. |
| I-2 | Status :8; C10 (e)/(f) :97-98; §10 STOP-1..5 "Ruled (x): ...Q<n>"; STOP-2/5 sentences deleted | RESOLVED in the plan (`grep -c Ruled` = 5; C10 (e) equals spec §21 item 16 :1659). One stale survivor in the TSV (M-1 below). |
| I-3 | gate `cwd=man`, FAIL lines in the miss | RESOLVED. `TOOLKIT_DIR=/scratch/code/shibboleth/mnemonic-toolkit ... --built` runs lint with no lint miss (see 4). |
| I-4 | third case appended to `ms_child_pass_two_seats_one_differs` :216 | RESOLVED (card route checked against `w14s3_cli.rs:825-830,911-929`, `child.rs:262-270`); see M-3 on fixture reach. |
| I-5 | C1 literal `j1.handback`, C3 equality, §5 New files, gate allow-list | RESOLVED (include_str paths resolve; `every_test_file_is_listed` skips non-.rs; gate allow-list entry present). |
| I-6 | C1 `pub mod sitting;`, `pub mod text;`, `pub mod handback;` | RESOLVED. |
| I-7 | passphrase clause replaced; "Outside the loop" paragraph | PARTIAL: see I-1 below (the without-`--passphrase` leg's expected exit/stderr is wrong). |
| I-8 | leg 4 leg 2 text | RESOLVED (D's child words in `--seeds` agree with `--keys @1`, so no SeedPlateDisagree; fi6 :1004-1030 shows the same shape passes). |
| I-9 | §7 text, C4/C6/C8/C11 `Part-of`/`Closes`, gate regexes, `owned_ok`, MINOR regex | RESOLVED (planted, see 4). |
| I-10 | §5 C7 line for L1407, spec §19 | RESOLVED (grep: `fj1_guard.rs:206` and `w14s1_cli.rs:1407` are the only K77 literals; users of `k_rehearsal` = fj2_t21 :339,478,560,636 and w14s1 :1952). Coverage-map row missing: M-2. |
| I-11 | spec §4.1, §15 ST-FILE-10, ST-RR-02 range, plan leg, TSV row | RESOLVED with one residual ambiguity (M-4). |

## Findings

### I-1 [fold-sonnet] (r1's fix text applied verbatim; the loop scenario is [pre-fold]) The `--seeds` seed-not-child cases of `ms_rr_same_refusals_as_root_run` have an impossible or wrong expected output

Location: `design/PLAN_w1_phase0.md:195` (loop scenario "a `--seeds` seed at a listed letter that is not the child (J3c
OldCInSeeds's form ...)", expected "exit equal; stderr equal after §14.6's table") and `:197` ("Outside the loop ...
once without it: exit 0 and the shipped `--seeds` warning ...").

Failure 1 (loop scenario). In the `--root -` run the root's children join the seed set (K36), so another seed's words at
letter D end in the refusal `mr: seed 1 and seed 0 are two different seeds with letter D: ...`. A `--root-record` run
does not add child seeds (§14.4 row "the children join the seed set": "not done"), so the same flags end in the seating
refusal for a seed that derives no seat's key. §14.6's table has no row for either line, so "stderr equal" cannot hold.
Run (scratch copy of 4e927cc7, `crates/mr-cli/tests/fi6_create_root.rs` probe, signet J1, keys from children, `--seeds`
= `own_seed('D',1,"")`):
- `--root -` (P3a): exit 1, last line `mr: seed 1 and seed 0 are two different seeds with letter D: make a new seed for one of them with a free letter; an heir holding both could not tell them apart`.
- same flags with no root (P3b, the record run's seating): exit 1, last line `mr: seed 1 (letter D, fp 2b8e2efe) derives no seat's key: a wrong seed or a wrong passphrase? drop it or fix it`.

Failure 2 (outside the loop, "once without it"). J1p's `--keys @1` is D's own-pass key; `--seeds` is D's bare child words.
`seating.rs:3540-3590` refuses a seed whose key at the seat differs from the key given (`SeedPlateDisagree`; create is
not a recovery verb). Run (P1, no root, `--keys` @0 bare B child, @1 child D with `own-pass-D`, `--seeds` D's bare words):
exit 1, `mr: seed 1 (letter D, fp fef1645d) derives no seat's key: a wrong seed or a wrong passphrase? drop it or fix it`.
The plan says exit 0. (The "with `--passphrase 1=own-pass-D`" leg is right: P2 exit 0, no `--seeds` warning text; it
prints the unrelated "passphrases are hard to remember" warning.) A Sonnet implementer meets a RED that cannot turn
GREEN, or weakens the row.

Fix (plan, two edits; the proxy runs above are the nearest runnable; the record run itself needs C4):
- `:195`: delete "a `--seeds` seed at a listed letter that is not the child (J3c OldCInSeeds's form: another seed's words at letter D); " from the loop's scenario list.
- `:197`, replace "once without it: exit 0 and the shipped `--seeds` warning for seed <n>, letter D, root 1 (the bare child's fingerprint is not the `child` line's)" with "once without it: exit 1, stderr holding the shipped `--seeds` warning for seed <n>, letter D, root 1 (the bare child's fingerprint is not the `child` line's) and ending `mr: seed <n> (letter D, fp <the bare child D's fingerprint>) derives no seat's key: a wrong seed or a wrong passphrase? drop it or fix it`; then, with the J1 hand-back (not J1p) and another seed's words (J3c OldCInSeeds's form) at letter D: exit 1, the same `--seeds` warning, ending `mr: seed <n> (letter D, fp <that seed's fingerprint>) derives no seat's key: ...` (the `--root -` run's `two different seeds` line does not occur in a record run: §14.4, K36 not done)".
Whether the warning precedes the refusal in the record run is §14.4's order (K32 before seating); the build records the order at RED. If the architect prefers to keep the loop scenario, §14.6 needs a row for these two lines (choice: architect).

## Minor (one line each)
- M-1 [pre-fold, an I-2 survivor] `design/PLAN_w1_phase0-coverage.tsv:151` still reads "(line only; reason wording is STOP-2)"; STOP-2 is ruled (b) and the plan row :186 asserts line and reason: drop the parenthesis.
- M-2 [fold-haiku] spec §19 now says `w14s1_cli.rs` L1407 `k_rehearsal` -> ST-C-07, but no coverage-map row quotes it (the old row quoted only the fj1_guard.rs part); the CHANGE line covers it, the map does not: add a TSV row owner "step C7; ms_stop7_successor_line_text".
- M-3 [fold-sonnet] third case of `ms_child_pass_two_seats_one_differs` (:216): `Sitting::new`, `ROOT1`, `z.get("R1B"/"R1D")`, `create_run`, `key_of`, `minted`, `card_of` are private to `w14s3_cli.rs` (:84, :558-, :760-, :803-); the text names only `with_fps` as the local copy, so the implementer must also copy the root zoo; say "copy those helpers and `ROOT1`'s words".
- M-4 [spec] §4.1 ST-FILE-10 "`<key'>` the key of the first such given line" is file order or grammar order undetermined for a block with two such lines (`verified, role, person`); fails closed, the printed key' differs: say "first in file order".
- M-5 [fold-sonnet] the fold report says the plan-mode gate run with `TOOLKIT_DIR` "ran" the lint; the lint is under `if mode == "built"` and does not run in plan mode. I ran `--built` with `TOOLKIT_DIR`: no lint miss (lint passes).
- M-6 [fold-haiku] C3 `ms_rr_matches_root_run` now asserts the J1 bytes first; the RED cell (:138) says "unknown flag: record run exits 2": add "the byte-equality assertion passes at RED (the codec is GREEN since C2)" so a mismatched builder is not mistaken for the RED reason.
- M-7 [fold-sonnet] third case passes at RED and the table row (:168 mutant cell) does not name its mutant: add "asking a letter that has a matching seat".
- M-8 [pre-fold] table :167 RED cell "no ST-C-03 for B or D; exit 1" is the state at the old head; the GREEN exit of (ii) is 0: write "exit 1 at RED (T23); (i) and (ii) exit 0 at GREEN".
- M-9 [pre-fold] plan :21 "build branch name and base are the coordinator's (STOP-4)" survives: STOP-4 ruled the base (cut from `design/refugium-os`, merge never rebase, one PR after `--built --full`); C0 does not say so (only §10 :440).

## Nit
none.

## 2. Create-input table (every command the fold adds or changes)

| Command | Run | Result |
|---|---|---|
| `TOOLKIT_DIR=<toolkit> bash scripts/plan-w1-phase0-gate.sh --built` (I-3) | yes, own target | no lint miss; 45 expected unbuilt-tree misses; lint FAIL path shown to print FAIL lines (planted a broken manual copy: `MISS: manual-mr lint fails or skipped the mr lines: [lint] FAIL: lychee reported issues | [lint] FAILED`) |
| `mr child --check --network signet <J1pp card>` (i)/(ii) | not runnable before C6 | expected checked against `child.rs:262-290,356-360` and §14.9 (exit 0, K70 text byte-equal, `letter B: matched`) |
| `mr child --check --network signet --letters D <mixed card>` (third case) | not runnable before C5 | checked against `child.rs:262-270` and `w14s3_cli.rs:911-930`: exit 1, `letter D (seat @2): not a child of this root as read: no words printed`, `bad = true`, no ask (a seat matches) |
| J1p `--root-record` + `--seeds` D words, with / without `--passphrase <n>=own-pass-D` | proxy (non-root create, same seating code) | with: exit 0 (P2); without: exit 1, not 0 (P1): I-1 |
| leg 4 leg 2 (`--seeds` D child, `--keys` as J1's, `record @1` changed) | not runnable before C4 | same shape as `fi6_create_root.rs:1004-1030` (seed = child, key = child: exit 0, no warning): consistent |
| `git diff 74f4c5990..f5979f780 ...` | yes | as briefed |

## 3. Case table (rows/legs the fold adds or changes)

| Row / leg | Input | Decided output | Cell status |
|---|---|---|---|
| both_letters_own (ii) | J1pp, `own-pass-B`, `own-pass-X`, default walk | exit 0; K70 for D; ST-C-04 D @1 next; `letter B: matched`; no T23 | decided |
| two_seats third case | mixed card, `--letters D`, `own-pass-D` unread | exit 1; no ST-C-03; D line seat @2; no ST-C-04; bytes = C0 baseline | decided |
| same_refusals outside loop, with `--passphrase` | J1p + D child words | exit 0, no `--seeds` warning | decided, correct |
| same_refusals outside loop, without | J1p + D bare words | plan: exit 0 | WRONG (exit 1): I-1 |
| same_refusals loop, `--seeds` not-child | J3c form | plan: equal stderr | cannot hold: I-1 |
| record_check leg 2 | D child words, `record @1` changed | exit 0, no ST-RR-06, no warning | decided, consistent |
| handback_strict ST-FILE-10 | key B role/fingerprint swapped | line 17, `role must come before fingerprint in this block` | decided (line numbers verified against §5/§18.1 J1: header 1-6, root 8-12, key B 14-19) |

## 4. Gate edits (planted, run)

- Plan mode, real FOLLOWUPS: PASS (0 misses). `FOLLOWUPS` with `w1-bi-01a (resolved C2)`: `MISS: OWNED w1-bi-01a: not owed-to-build as a line of W1 phase 0`.
- `--built`, FR and FC: no OWNED or MINOR miss (only the unbuilt-tree misses).
- `--built --full`, FC (all five OWNED and `w1-spec-r1p-m4` `(resolved C11)`): no OWNED or MINOR miss; fmt, clippy, nextest (4712/34), doctest, rustdoc, vendor ok.
- `--built --full`, real FOLLOWUPS: `MISS: OWNED w1-bi-01a/-16/-19/-20/-21: not resolved as a line of W1 phase 0` (5): the Final cannot pass with lines open (check can fail).
- Allow-list: `crates/mr-codec/tests/fixtures/j1.handback` accepted (regex present; not run on a built diff).
- Lint call: `cwd=man` works (lint OK with cspell, 44 files in r1's account).

## 5. Consistency greps

Replaced texts: `mod sitting;` (0 survivors), `Closes `w1-bi-16` (code part)` (0), `exit 1, ST-C-04 for D after` (0), "Until ruled"/"after the ruling" (0), `w14s1_cli.rs` L1407 `use)` in spec/TSV (0). Survivors: M-1 (TSV :151), M-9 (plan :21).

## 6. ST-FILE-10

§15 row (spec :1073), ST-RR-02 range (:1183 "ST-FILE-01 … ST-FILE-10"), §4.1 text (:219) and the plan leg (:186) agree; message `<key> must come before <key'> in this block` with key=role, key'=fingerprint. The spec gate (controller) passes with the row.

## Accounting

Fold commit f5979f780 authored by Claude Haiku 5.5 (claude-haiku-5-5; partial, transcription) and Claude Sonnet 5.5 medium (claude-sonnet-5-5; completion). Per source: [fold-sonnet] I-1 (r1's text applied), M-3, M-5, M-7; [fold-haiku] M-2, M-6; [pre-fold] M-1, M-8, M-9; [spec] M-4. Of 1 I + 8 M + 0 N, I-1 and 6 minors (M-2..M-7) come from the fold commit.

## Design concern (ungraded)
The C4 step (22 rows) and the J1p/J1pp fixtures all rest on one card; a record run's `--seeds` interplay with `--keys` (SeedPlateDisagree) is richer than the plan's legs; consider one row that pins the record run's seating refusals.

## Provenance
Reviewer: Claude Sonnet 5.5 (claude-sonnet-5-5), medium. Scratch: /scratch/cache/r2rev (probe copy `src/`, logs).
0 C / 1 I / 9 M / 0 N
