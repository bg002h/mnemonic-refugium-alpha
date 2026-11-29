**⚠ architect claude-opus-5-5: 3 answered; 0 prior rulings changed; 1 C-class defect found in an accepted fix text (I-1), replaced**

Architect: Claude Opus 5.5 (claude-opus-5-5), 2026-11-17. Standing brief `coordinator/briefs/architect-standing.md`; question file
`coordinator/briefs/architect-w1-plan-r1-choices.md`. Brian is asleep and architects decide for him until 08:00 MST 11-18, so every point
below is ruled; nothing is left open for him.
Inputs: mr `plan/w1-sitting` 4f392a051; review `design/agent-reports/review-plan-w1-sitting-r1.md` (0C/10I/19M/2N). All runs were in the
scratch copy `/scratch/cache/arch-w1-r1` (a `git archive` of 4f392a051, with history fetched so the gate's `BASE` 6e93ca316 resolves),
`CARGO_TARGET_DIR=/scratch/cache/target-arch-w1-r1`, cargo 1.85.0.

## Result
- Patch: `/scratch/cache/arch-w1-r1.patch` (318 lines, sha256 `8e114339b02709f464b800687ca39ba693a8cdc13a54b2230ab340c4a78bb4e3`). It touches
  `design/{SPEC_mr_sitting.md, PLAN_w1_sitting.md, PLAN_w1_sitting-coverage.tsv, FOLLOWUPS.md}`. It was made by
  `/scratch/cache/arch-w1-r1-scratch/apply.py`, which asserts that each replacement matches exactly once, then `git diff 4f392a051`.
- In a fresh `git archive 4f392a051` copy (`/scratch/cache/arch-w1-r1-check2`), `git apply --check` returns rc 0. Applying the patch to a
  second archive copy gives a `design/` that is identical (`diff -r`) to the gated copy's.
- Gate at head, before the patch: `RESULT: PASS (0 misses; 856 coverage rows; 112 spec rows; 137 plan rows; 17 filters; mode plan)`.
- **Gate on the patched copy: `RESULT: PASS (0 misses; 859 coverage rows; 112 spec rows; 141 plan rows; 17 filters; mode plan)`, `GATE PASS`, rc 0.**
- The gate's count check can fail. Planted `FILTER mr-sitting 13` for `verify::ms_` (it should be 14) gives
  `MISS: the mr-sitting FILTER counts add to 113, the table has 114 non-family rows`, `GATE FAIL`.

## Q1. I-3: a typed plate that does not read
**Ruling: the reviewer's second option. In `sit`, a typed plate that §8.2 would refuse is ST-PL-07 at once: no ST-BR text and no
passphrase prompt. `verify` keeps §12.1 as written (an ST-BR refusal, then ST-V-01 again), and a row now tests it.**

Why: the reviewer's first option ("ST-BR-02 … ST-BR-05, then ST-PL-03 again") traps the holder. If a plate is mis-engraved into a non-list word or a
failing checksum, ST-PL-03 asks for it again forever. The only ways out are ST-PL-09's `e` (engrave again) and `s` (skip), and both are
reached only after ST-PL-07 or ST-PL-08 (spec :628-630). Ending input instead stops the session and loses its draws. ST-PL-07's own text
(:1147, "a character is mistyped or mis-engraved. Type it again from the steel; if it fails again, engrave it again") already describes
this case, so no new wording is needed. That makes it the smaller and the correct option. `verify` writes nothing (B38), so asking again
there traps nothing. §11.3 (brought keys) runs steps 3-5, so the same rule covers it.

Vector, computed (`/scratch/cache/arch-w1-r1-scratch/swap24.py` with vendor `bip39` English):
- the §9.6 entropy `2348124f…f6b6` passes its checksum;
- word 24 is `swear`, whose top 3 bits are 6, and the first other list word with those bits is `scale`;
- the swapped words fail the checksum (`False`), and a decoder that skips the checksum gets equal entropy (`True`), which is the mutant;
- none of the 255 other same-top-3 words passes the checksum.

What changes:
- **SPEC §11.2 step 3**, after "Each asked once.": "The typed plate is read as §8.2's input; one that §8.2 refuses (ST-BR-02 … ST-BR-05)
  prints no ST-BR text and asks no passphrase: it is ST-PL-07 at once, then step 5."
- **PLAN §4**: legs 15 (`ms_sit_plate_mistyped` leg 1, RED at S8) and 16 (`ms_verify_key_match` leg 1, RED at S22). The texts are the
  reviewer's, renumbered, with "as in leg 15" and the computed `scale`.
- **TSV**: a new row for the sentence, owned by `ms_sit_plate_mistyped`. L427's owner becomes `ms_verify_key_match`.
- A fold is needed: apply the patch.

## Q2. I-10: `made-by`'s commit against K23's stamp
**Ruling: option (a), and the reader is not widened. `sit` writes K23's stamp as `<commit8>` when it is 8 lowercase hex, else `00000000`.
`--version` prints the stamp as it is.**

Why:
- §18.1 already uses `00000000` as the fixture's commit (spec :1391; `j1-lf.handback` L5).
- The shipped reader (`crates/mr-codec/src/sitting/handback.rs` L280-294) refuses both raw stamps. Run here:
  `(unknown): line 5 … made-by is mr-sitting, a version with no space, and the commit in parentheses (8 lowercase hex digits)`, and the
  same for `(ee692025-dirty)`.
- Option (b) would change shipped phase-0 code and mr-gui's I2 reader in another repository, which costs more build and review.
- The build defect is real. `mr --version`, built in the scratch copy after the design edits, prints `mr 0.1.0-alpha.1 (4f392a05-dirty)`.
  Under (a) that tree still writes an I2 the reader accepts.

RED row `ms_made_by_stamp` (a plan row; unit test in `src/version.rs`; RED at S4, GREEN at S5) was run as a scratch test against the real
reader (`arch-w1-r1-scratch/arch_made_by.rs`, added to `crates/mr-codec/tests/sitting.rs` in the copy and then removed). Each run is
`cargo nextest run --locked -p mr-codec -E 'test(/^sitting::(ms_made_by_stamp|arch_reader_refuses_raw_stamps)$/)'`:
- RED (stub): rc 100, `panicked at …:1322:22: not implemented`.
- Plant (the stamp passed through as is): rc 100, `assertion left == right failed: stamp "ee692025-dirty"`.
- GREEN: rc 0, both tests pass. Every stamp in `ee692025`, `ee692025-dirty`, `unknown`, `EE692025`, `ee69202` and `""` maps to a field
  the shipped reader parses.

What changes:
- **SPEC §3.1**, after "(K23).": "Its parenthesis holds K23's stamp as `mr --version` prints it (`<commit8>`, `<commit8>-dirty` or
  `unknown`); what I2 records is §5's."
- **SPEC §5**, after "(8 lowercase hex).": "`sit` writes K23's stamp as `<commit8>` when it is 8 lowercase hex, else `00000000` (a build
  outside a clean checkout: `unknown`, `<commit8>-dirty`)."
- **PLAN**:
  - a table row and definition for `ms_made_by_stamp`;
  - S4's skeleton gains `version.rs`, and S4's printed filter gains `version`;
  - S5 gains `--version` and `version::made_by_commit`;
  - the units FILTER becomes 7 -> 8 with `version` added;
  - the `ms_cli_args_and_version` definition says `(<stamp>)` equals `mr --version`'s, taken through `common::mr_bin()` (I-8);
  - leg 17 (`ms_sit_handback_atomic` leg 1, RED at S8; mutant: the stamp written as is).
- **TSV**: two new rows, one for the §3.1 sentence and one for the §5 sentence.
- A fold is needed.

## Q3. I-1 … I-10 taken together
**C-class defect in I-1's accepted text, replaced (it is in the patch).** I-1's `script` leg cannot pass against a correct build, for three
reasons, all run here:
- The pty echoes piped stdin into `script`'s output, so ST-LOG-01 is not its first line. `printf '\nabc\n' | script -qc 'sleep 0.5; echo
  FIRST >&2; …'` gives `\r\n abc\r\n FIRST`.
- `script -qc 'exit 3' /dev/null` exits 0, so "exit 0" is vacuous unless `script` runs with `-e`.
- On a pty, answers typed ahead are lost at `mr root`'s no-echo prompts. `mr --network signet root --letters B --from coins` in the
  wrapper under `script -qec`, with the full stdin, hung at `this root's passphrase again:`. The same stdin piped without `script`
  exited 0.

The replacement:
- The `TMUX` and `STY` legs keep the full stdin and expect exit 0.
- The `script` leg is `script -qec '<wrapper>' /dev/null` with one empty line of stdin. Its expected output, with `\r` and ST-HARD-01
  lines removed, has ST-LOG-01 `script` exactly once, before the first ST-UI-01 and before the coin prompt. Its last line is
  `mr: coins: give exactly 237 flips (H/T), you gave 0`, exit 2. This is what `mr` printed here for the same stdin (rc 2).

Conflicts reconciled (no other C-class defect found):
- **Shared text:** I-1 and I-9 both edit PLAN :330-336. I-9's parenthesis replaces I-1's "delete `ms_logger_detected` from L336" and
  already leaves the row out.
- **Shared bullet:** I-2's "same words in §6's first bullet" are appended to that bullet, and I-4's new bullet follows it.
- **Leg numbers:** I-3 and I-7 both proposed legs 11 and 12. The final numbering is: I-7 legs 11, 12 and 13 (the reviewer's "same leg for
  `ms_sit_brought_24`"); 14; I-3 legs 15 and 16; I-10 leg 17.
- **I-7's edit to `ms_verify_root_match`:** I-7 asked to edit that row's TRACE Run cell. The plan copies spec cells verbatim (PLAN :57-58),
  so this is leg 14 instead: the I2 is leg 11's, `r` is typed, and the code covers its `<fpB>,<fpD>`. The spec Run cell ("root words,
  passphrases") allows it.
- **I-5 with I-6:** at S22 `verify` reads I1 and I2 (I-5's S7) and then panics, so the three new rows and `ms_handback_pairing` all fail
  with exit 101.
- **I-6 table rows:** I-6 gave definitions only, so its three table rows (Kind, File, Step, RED, Wrong) are written in the patch from its
  own mutants.
- **TSV L446-447:** L446 keeps `ms_verify_grown_mismatch` and adds the three new rows; L447 is owned by the three new rows.

**Reconciled counts** (base -> patched; the gate passes on the patched copy):

| What | Base | Patched |
|---|---|---|
| mr-sitting non-family rows | 110 | 114 (+3 from I-6, +1 from I-10) |
| `start::` | 8 | 9 |
| `sit_core::` | 18 | 17 |
| `verify::` | 11 | 14 |
| units | 7 | 8 |
| non-family rows in total (23 codec, 1 mr-cli) | 134 | 138 |
| finished build | 4761 + 174 + N | 4761 + 178 + N |
| plan rows | 137 | 141 |
| coverage rows | 856 | 859 |

Unchanged: codec 23, mr-cli 1, parity 40, FILTER lines 17, spec rows 112. The 13 mr-sitting FILTER built counts sum to 114, which matches
the table.

The 19 Minors and 2 Nits are filed in a new FOLLOWUPS section as `w1-plan-r1-m1` … `m19` and `w1-plan-r1-n1` … `n2`, all
`(deferred-minor)` and unfixed. Their L-numbers are noted as the plan's at 369f2e52d. The gate's MINOR set is `w1-spec-*` only, so these
lines do not affect it. `w1-plan-r1-m1` (the count leaves out `all.rs`'s own `every_test_file_is_listed`) still applies to the 178.

I-2's S0 check was run as printed. It prints `no script ancestor` (rc 0), and under `script -qec` it prints `script ancestor` (rc 1).

## FYI Brian (holder-visible wording ruled; no question)
- A plate typed at a `sit` plate check that does not read as a seed now gets ST-PL-07 ("a character is mistyped or mis-engraved…") and
  then ST-PL-09. It no longer gets ST-BR-02's "word <n>…" position hint. `verify` keeps the hint.
- A `mr-sitting` built outside a clean checkout records `made-by mr-sitting <version> (00000000)` in the hand-back, which mr-gui may show.
  `mr-sitting --version` prints `(unknown)` or `(<commit8>-dirty)` as `mr --version` does.
- No new printed text was added.

## Essential files
- `/scratch/cache/arch-w1-r1.patch` (all of it)
- `design/PLAN_w1_sitting.md` (patched): :84-111, :170-171, :188-332 (rows table), :334-346, :398-425 (plan-row definitions),
  :445-451 (legs 11-17), :497-508 (§6), :634-657 (§8 counts and FILTERs)
- `design/SPEC_mr_sitting.md` (patched): :91-93, :370, :613-633, :640-646
- `design/agent-reports/review-plan-w1-sitting-r1.md` :10-59, :86-90
- `crates/mr-codec/src/sitting/handback.rs` :280-294; `crates/mr-cli/src/root.rs` :53-110

Counts: C 1 (I-1's accepted fix text, replaced in the patch) / I 0 / M 0 / N 0; rulings 3; prior rulings changed 0.
